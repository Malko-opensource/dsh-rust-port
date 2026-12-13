use super::{
    row::{self, Envelope},
    safe_int, Result,
};
use crate::{session_sql::SqlFile, wire::WireText};
use rusqlite::{
    params, params_from_iter, types::Value, Connection, OptionalExtension, TransactionBehavior,
};
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};

enum Kind {
    Object(&'static [Field]),
    Integer,
    Text,
    Boolean,
}
struct Field(&'static str, Kind, bool);
struct Table {
    name: &'static str,
    version: i64,
    types: &'static [&'static str],
    objects: &'static [&'static str],
    create: &'static str,
    drop_sql: &'static str,
    views: &'static [(&'static str, SqlFile)],
    insert: &'static str,
    derive: fn(&Envelope) -> Option<Vec<Value>>,
}
struct Parsed(HashMap<String, Value>);
impl Parsed {
    fn read(fields: &[Field], data: &RawValue) -> Option<Self> {
        let mut values = HashMap::new();
        Self::collect(fields, data, "", &mut values)?;
        Some(Self(values))
    }
    fn collect(
        fields: &[Field],
        raw: &RawValue,
        prefix: &str,
        out: &mut HashMap<String, Value>,
    ) -> Option<()> {
        struct Object;
        impl<'de> Visitor<'de> for Object {
            type Value = HashMap<String, &'de RawValue>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                mut m: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                let mut entries = HashMap::new();
                while let Some(key) = m.next_key::<WireText>()? {
                    let v = m.next_value()?;
                    if let Ok(k) = String::from_utf16(&key.0) {
                        entries.insert(k, v);
                    }
                }
                Ok(entries)
            }
        }
        let mut de = serde_json::Deserializer::from_str(raw.get());
        let entries = de.deserialize_map(Object).ok()?;
        for Field(key, kind, optional) in fields {
            let Some(v) = entries.get(*key) else {
                if *optional {
                    continue;
                }
                return None;
            };
            let path = format!("{prefix}{key}");
            let value = match kind {
                Kind::Integer => Value::Integer(row::integer(v).ok()?),
                Kind::Boolean => {
                    Value::Integer(i64::from(serde_json::from_str::<bool>(v.get()).ok()?))
                }
                Kind::Text => Value::Text(String::from_utf16_lossy(
                    &serde_json::from_str::<WireText>(v.get()).ok()?.0,
                )),
                Kind::Object(nested) => {
                    Self::collect(nested, v, &(path + "."), out)?;
                    continue;
                }
            };
            out.insert(path, value);
        }
        Some(())
    }
    fn get(&self, path: &str) -> Value {
        self.0.get(path).cloned().unwrap_or(Value::Null)
    }
}

include!("derived_contract.rs");

fn entries(db: &Connection, file: SqlFile) -> Result<HashMap<String, i64>> {
    let mut q = db.prepare_cached(file.text()?)?;
    let pairs = q
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(pairs)
}

pub(super) fn install(db: &Connection) -> Result<()> {
    use SqlFile::*;
    db.execute_batch(DerivedCreateRegistry.text()?)?;
    let names: Vec<_> = TABLES.iter().map(|t| t.name).collect();
    db.execute(
        DerivedMarkUnmaintainedBehind.text()?,
        [serde_json::to_string(&names)?],
    )?;
    let versions = entries(db, DerivedRegisteredVersions)?;
    let mut q = db.prepare(StoreObjectNames.text()?)?;
    let objects = q
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<HashSet<String>>>()?;
    let stale: Vec<_> = TABLES
        .iter()
        .filter(|t| {
            versions.get(t.name) != Some(&t.version)
                || !t.objects.iter().all(|n| objects.contains(*n))
        })
        .collect();
    for t in stale.iter().rev() {
        db.execute_batch(t.drop_sql)?;
    }
    let populated = db
        .query_row(StoreAnyEvent.text()?, [], |_| Ok(()))
        .optional()?
        .is_some();
    for t in stale {
        db.execute_batch(t.create)?;
        for (view, sql) in t.views {
            db.execute_batch(&format!("CREATE VIEW {view} AS {}", sql.text()?))?;
        }
        db.execute(
            DerivedRecordDerivation.text()?,
            params![t.name, t.version, populated.then_some(0)],
        )?;
    }
    if db
        .query_row(StoreHasStatistics.text()?, [], |_| Ok(()))
        .optional()?
        .is_none()
    {
        db.execute_batch(StoreAnalyze.text()?)?;
    }
    Ok(())
}

fn insert(
    db: &Connection,
    segment: i64,
    event: &Envelope,
    selected: impl Fn(&str) -> bool,
) -> Result<()> {
    for t in TABLES
        .iter()
        .filter(|t| t.types.contains(&event.name.as_str()) && selected(t.name))
    {
        let Some(values) = (t.derive)(event) else {
            continue;
        };
        let params = [Value::Integer(segment), Value::Integer(event.seq)]
            .into_iter()
            .chain(values);
        let result = db
            .prepare_cached(t.insert)
            .and_then(|mut q| q.execute(params_from_iter(params)));
        if let Err(err) = result {
            if db.is_autocommit() {
                return Err(err.into());
            }
            eprintln!("Session derivation {} at seq {}: {err}", t.name, event.seq);
        }
    }
    Ok(())
}

pub(super) fn restored(db: &Connection, segment: i64, event: &Envelope) -> Result<()> {
    insert(db, segment, event, |_| true)
}

fn rebuild(
    db: &mut Connection,
    stop: &std::sync::atomic::AtomicBool,
    maintenance: &super::compaction::Gate,
) -> Result<()> {
    use SqlFile::*;
    let types: Vec<_> = TABLES
        .iter()
        .flat_map(|t| t.types.iter().copied())
        .collect();
    let types = serde_json::to_string(&types)?;
    while !stop.load(std::sync::atomic::Ordering::Acquire) {
        let Some(_writing) = maintenance.write_until_stopped(stop) else {
            return Ok(());
        };
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut behind = entries(&tx, DerivedTablesBehind)?;
        behind.retain(|name, _| TABLES.iter().any(|t| t.name == name));
        let Some(first) = behind.values().copied().min() else {
            tx.commit()?;
            return Ok(());
        };
        let mut scanned = 0;
        let mut n = 0;
        {
            let mut q = tx.prepare_cached(DerivedEventsAfter.text()?)?;
            let mut stream = q.query(params![
                first,
                &types,
                crate::session_sql::REBUILD_CHUNK_EVENTS
            ])?;
            while let Some(raw) = stream.next()? {
                n += 1;
                scanned = safe_int(raw.get("event_no")?)?;
                let seq = raw.get("seq")?;
                let segment = safe_int(raw.get("segment_id")?)?;
                let event =
                    row::decode(raw).and_then(|f| row::envelope(&serde_json::to_string(&f)?, seq));
                match event {
                    Ok(event) => insert(&tx, segment, &event, |name| {
                        behind.get(name).is_some_and(|v| *v < scanned)
                    })?,
                    Err(e) => eprintln!("Session derivation skipped event {scanned}: {e}"),
                }
            }
        }
        let done = n < crate::session_sql::REBUILD_CHUNK_EVENTS;
        for (name, cursor) in behind {
            tx.execute(
                DerivedAdvanceCursor.text()?,
                params![(!done).then_some(scanned.max(cursor)), name],
            )?;
        }
        tx.commit()?;
        if done {
            return Ok(());
        }
        std::thread::yield_now();
    }
    Ok(())
}

pub(super) fn busy(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseBusy)
    )
}

pub(super) struct Worker {
    pub file: same_file::Handle,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(
        file: same_file::Handle,
        mut db: Connection,
        cold: Option<super::cold_writer::ColdMaintenance>,
        maintenance: std::sync::Arc<super::compaction::Gate>,
    ) -> Result<Self> {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let behind = entries(&db, SqlFile::DerivedTablesBehind)?;
        let needs_rebuild = TABLES.iter().any(|t| behind.contains_key(t.name));
        let join = if needs_rebuild || cold.is_some() {
            let requested = stop.clone();
            Some(
                std::thread::Builder::new()
                    .name("Session derivations".into())
                    .spawn(move || {
                        while needs_rebuild && !requested.load(std::sync::atomic::Ordering::Acquire)
                        {
                            match rebuild(&mut db, &requested, &maintenance) {
                                Ok(()) => break,
                                Err(e) if e.downcast_ref::<rusqlite::Error>().is_some_and(busy) => {
                                    std::thread::park_timeout(std::time::Duration::from_millis(
                                        crate::session_sql::REBUILD_BUSY_RETRY_MS,
                                    ));
                                }
                                Err(e) => {
                                    eprintln!("SQLite Session derivation rebuild failed: {e}");
                                    break;
                                }
                            }
                        }
                        if let Some(cold) = cold {
                            cold.run(&mut db, &requested);
                        }
                    })?,
            )
        } else {
            None
        };
        Ok(Self { file, stop, join })
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        if let Some(thread) = self.join.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}
