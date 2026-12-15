use super::{row, safe_int, Result};
use crate::session_files::Encoding;
use crate::session_sql::{
    SqlFile, APPLICATION_ID, EVENT_CODEC_UNREADABLE, FRAME_TABLES, SCHEMA_VERSION, TABLES,
    V2_TABLES,
};
use rusqlite::{params, Connection, TransactionBehavior};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

fn tables(db: &Connection, query: SqlFile) -> Result<HashSet<String>> {
    let mut q = db.prepare(query.text()?)?;
    let rows = q
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<HashSet<String>>>()?;
    Ok(rows)
}

fn frames(db: &Connection, compression: Encoding) -> Result<()> {
    use SqlFile::*;
    let present = tables(db, Upgrade1To2TableNames)?;
    if FRAME_TABLES.iter().any(|s| !present.contains(*s)) {
        return Err("schema version 1 is stored without the tables of the frame layout".into());
    }
    db.execute_batch(Upgrade1To2RetireV1Objects.text()?)?;
    db.execute_batch(SchemaV2.text()?)?;
    let segments = {
        let mut q = db.prepare(Upgrade1To2SegmentsParentsFirst.text()?)?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<u64>>(2)?,
                    r.get::<_, u64>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows
    };
    let bases: HashMap<_, _> = segments.iter().map(|(id, _, _, n)| (id, *n)).collect();
    let mut insert = db.prepare(Upgrade1To2InsertSegment.text()?)?;
    for (id, parent, end, base) in &segments {
        if let Some(parent) = parent {
            let parent_base=bases.get(parent).ok_or_else(||format!("schema version 1 Segment \"{id}\" names parent \"{parent}\", which is not stored"))?;
            if parent_base.checked_add(end.unwrap_or(0)) != Some(*base) {
                return Err(format!(
                    "schema version 1 Segment \"{id}\" has an inconsistent parent end"
                )
                .into());
            }
        }
        insert.execute(params![id, parent, base])?;
    }
    drop(insert);
    db.execute_batch(Upgrade1To2InsertSessions.text()?)?;
    let mut damaged = Vec::new();
    {
        let mut q = db.prepare(Upgrade1To2FramesBySegment.text()?)?;
        let mut events = db.prepare(Upgrade1To2InsertEvent.text()?)?;
        let mut frames = q.query([])?;
        let mut previous = None;
        let mut time = 0;
        while let Some(frame) = frames.next()? {
            let id: i64 = frame.get("frame")?;
            let segment: i64 = frame.get("segment_id")?;
            let uuid: String = frame.get("segment_uuid")?;
            let base = super::count(frame.get("base_seq")?)?;
            let start = super::count(frame.get("start_seq")?)?;
            let end = super::count(frame.get("end_seq")?)?;
            if end == 0 {
                return Err("schema version 1 frame has an invalid end".into());
            }
            let codec: i64 = frame.get("codec")?;
            let payload: Vec<u8> = frame.get("payload")?;
            if previous != Some(segment) {
                time = 0;
                previous = Some(segment);
            }
            let bytes = if codec == crate::session_sql::FRAME_CODEC_ZSTD {
                row::decompress(&payload, u32::MAX as usize).ok()
            } else {
                Some(payload)
            };
            let text = bytes.as_deref().map(String::from_utf8_lossy);
            let mut lines = text.as_ref().map(|s| s.split('\n'));
            for offset in start..end {
                let seq = safe_int(base.checked_add(offset).ok_or("frame sequence overflow")?)?;
                let decoded = lines
                    .as_mut()
                    .and_then(|l| l.next())
                    .ok_or_else(|| "missing or unreadable frame event".into())
                    .and_then(|line| row::envelope(line, seq));
                match decoded {
                    Ok(e) => {
                        let (codec, data) = e.payload(compression)?;
                        time = e.time;
                        events.execute(params![
                            segment,
                            e.seq,
                            e.name,
                            e.time,
                            e.surface,
                            e.sources,
                            e.ignorable,
                            codec,
                            data
                        ])?;
                    }
                    Err(reason) => {
                        if damaged.last() != Some(&id) {
                            damaged.push(id);
                            eprintln!("SQLite Session upgrade set aside frame at {} of Segment {uuid}: {reason}",base+start);
                        }
                        events.execute(params![
                            segment,
                            seq,
                            crate::session_sql::UNREADABLE_TYPE,
                            time,
                            None::<String>,
                            None::<String>,
                            None::<i64>,
                            EVENT_CODEC_UNREADABLE,
                            &[] as &[u8]
                        ])?;
                    }
                }
            }
        }
    }
    {
        let mut query = db.prepare(Upgrade1To2OrphanFrames.text()?)?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let uuid: String = row.get("segment_uuid")?;
            let start = super::count(row.get("start_seq")?)?;
            damaged.push(row.get::<_, i64>("frame")?);
            eprintln!("SQLite Session upgrade set aside orphan frame at {start} of Segment {uuid}");
        }
    }
    if !damaged.is_empty() {
        db.execute_batch(Upgrade1To2CreateFramesSetAside.text()?)?;
        db.execute(
            Upgrade1To2SetAsideFrames.text()?,
            [serde_json::to_string(&damaged)?],
        )?;
    }
    db.execute_batch(Upgrade1To2DropV1Tables.text()?)?;
    Ok(())
}

fn identity(db: &Connection) -> Result<(i64, i64)> {
    Ok((
        db.pragma_query_value(None, "application_id", |r| r.get(0))?,
        db.pragma_query_value(None, "user_version", |r| r.get(0))?,
    ))
}

pub(super) fn validate(db: &Connection, path: &Path) -> Result<bool> {
    let (app, version) = identity(db)?;
    let refused = |reason: &str| {
        format!(
            "SQLite persistence database \"{}\" {reason}; it is left unchanged",
            path.display()
        )
    };
    let present = tables(db, SqlFile::StoreTableNames)?;
    if app == 0 && version == 0 {
        if !present.is_empty() {
            return Err(refused("is not a Session database").into());
        }
        return Ok(false);
    }
    if app != APPLICATION_ID {
        return Err(refused("belongs to another application").into());
    }
    if version > SCHEMA_VERSION {
        return Err(refused(&format!("has schema version {version}, newer than version {SCHEMA_VERSION} of this build; open it with the release that wrote it")).into());
    }
    if version != SCHEMA_VERSION {
        if !crate::session_sql::MIGRATIONS
            .iter()
            .any(|(from, _, _)| *from == version)
        {
            return Err(refused(&format!(
                "has schema version {version}, which this build cannot upgrade"
            ))
            .into());
        }
        return Ok(false);
    }
    if TABLES.iter().any(|k| !present.contains(*k)) {
        return Err(refused(&format!("has schema version {version} without its tables")).into());
    }
    Ok(true)
}

pub(super) fn upgrade(db: &mut Connection, path: &Path, compression: Encoding) -> Result<()> {
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL; PRAGMA page_size=16384; PRAGMA journal_size_limit=67108864;")?;
    let deadline = std::time::Instant::now()
        + std::time::Duration::from_millis(crate::session_sql::BUSY_TIMEOUT_MS);
    loop {
        match db.execute_batch("PRAGMA journal_mode=WAL") {
            Ok(()) => break,
            Err(e)
                if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy)
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::yield_now()
            }
            Err(e) => return Err(e.into()),
        }
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !validate(&tx, path)? {
        let (_, mut version) = identity(&tx)?;
        if version == 0 {
            tx.execute_batch(SqlFile::SchemaV3.text()?)?;
            tx.pragma_update(None, "application_id", APPLICATION_ID)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        } else {
            while version < SCHEMA_VERSION {
                let &(_, next, migration) = crate::session_sql::MIGRATIONS
                    .iter()
                    .find(|(from, _, _)| *from == version)
                    .ok_or("missing SQLite migration")?;
                let step: Result<()> = match migration {
                    crate::session_sql::Migration::Frames => frames(&tx, compression),
                    crate::session_sql::Migration::Cold => (|| {
                        let present = tables(&tx, SqlFile::Upgrade2To3TableNames)?;
                        if V2_TABLES.iter().any(|s| !present.contains(*s)) {
                            return Err(
                                "schema version 2 is stored without the event-row tables".into()
                            );
                        }
                        tx.execute_batch(SqlFile::Upgrade2To3AddColdStorage.text()?)?;
                        Ok(())
                    })(),
                };
                step.map_err(|e|format!("Upgrading SQLite persistence database \"{}\" from schema version {version} to {} failed: {e}",path.display(),next))?;
                version = next;
                tx.pragma_update(None, "user_version", version)?;
            }
        }
        validate(&tx, path)?;
    }
    super::derived::install(&tx)?;
    tx.commit()?;
    Ok(())
}
