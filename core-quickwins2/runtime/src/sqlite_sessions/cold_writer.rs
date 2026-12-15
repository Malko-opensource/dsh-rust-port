//! Publish complete Session archives and evict inline bytes only after verified publication.
use super::{
    archive::{self, Locator},
    count, row, write, Result, SqliteSessions,
};
use crate::{
    session_files::{sqlite_header, Header},
    session_history::{Fields, Replay},
    session_lease::{LeaseError, StoreWriteLease},
    session_sql::{SqlFile, ARCHIVE_INTERVAL_MS, MAX_ARCHIVE_BYTES, MAX_COMPRESSED_BYTES},
    wire::WireText,
};
use rusqlite::{params, Connection, TransactionBehavior};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

#[path = "cold_write_contract.rs"]
mod port;

pub(super) struct ColdMaintenance {
    database: PathBuf,
    root: PathBuf,
    directory: PathBuf,
    file: same_file::Handle,
    age: i64,
    writers: write::Writers,
    failure: Arc<Mutex<Option<&'static str>>>,
    maintenance: Arc<super::compaction::Gate>,
}

struct Candidate {
    key: i64,
    id: String,
    raw_header: String,
    head: i64,
    inherited: i64,
    events: i64,
    opened_at: i64,
}

struct Published {
    path: PathBuf,
    locator: Locator,
    keep: bool,
}

impl Drop for Published {
    fn drop(&mut self) {
        if !self.keep {
            if let Err(error) = fs::remove_file(&self.path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    eprintln!("SQLite Session archive cleanup failed: {error}");
                }
            }
        }
    }
}

impl ColdMaintenance {
    pub(super) fn configured(
        store: &SqliteSessions,
        db_file: &same_file::Handle,
    ) -> Result<Option<Self>> {
        let Some(age) = store.cold_after_ms else {
            return Ok(None);
        };
        let file = same_file::Handle::from_path(&store.database)?;
        if file != *db_file {
            return Err("SQLite Session database changed during archive setup".into());
        }
        Ok(Some(Self {
            database: store.database.clone(),
            root: store.files.root.clone(),
            directory: store.database.with_extension("sqlite.cold"),
            file,
            age,
            writers: store.writers.clone(),
            failure: store.write_failure.clone(),
            maintenance: store.maintenance.clone(),
        }))
    }

    pub(super) fn run(&self, db: &mut Connection, stop: &AtomicBool) {
        if let Err(error) = self.sweep(db, stop) {
            if !stop.load(Ordering::Acquire) {
                eprintln!("SQLite Session archive maintenance failed: {error}");
            }
        }
    }

    fn sweep(&self, db: &mut Connection, stop: &AtomicBool) -> Result<()> {
        let mut after = 0;
        while !stop.load(Ordering::Acquire) {
            if let Some(failure) = *self.failure.lock().unwrap() {
                return Err(failure.into());
            }
            let batch = {
                let Some(_reading) = self.maintenance.write_until_stopped(stop) else {
                    return Ok(());
                };
                let cutoff = super::warm::now()?.saturating_sub(self.age);
                candidates(db, after, cutoff)?
            };
            let count = batch.len();
            for candidate in batch {
                if stop.load(Ordering::Acquire) {
                    return Ok(());
                }
                after = candidate.key;
                if let Err(error) = self.archive(db, &candidate, stop) {
                    if !matches!(
                        error.downcast_ref::<LeaseError>(),
                        Some(LeaseError::Owned(_))
                    ) {
                        eprintln!(
                            "SQLite Session archive failed for {}: {error}",
                            candidate.id
                        );
                    }
                }
                std::thread::yield_now();
            }
            if count < port::ARCHIVE_BATCH {
                after = 0;
                if !stop.load(Ordering::Acquire) {
                    std::thread::park_timeout(Duration::from_millis(ARCHIVE_INTERVAL_MS));
                }
            } else {
                std::thread::yield_now();
            }
        }
        Ok(())
    }

    fn archive(
        &self,
        db: &mut Connection,
        candidate: &Candidate,
        stop: &AtomicBool,
    ) -> Result<bool> {
        let id = WireText(candidate.id.encode_utf16().collect());
        if self.writers.lock().unwrap().contains_key(&id) {
            return Ok(false);
        }
        let header = sqlite_header(&candidate.raw_header)?;
        if header.id != id {
            return Err("SQLite Session identity mismatch".into());
        }
        let log = {
            let Some(_reading) = self.maintenance.write_until_stopped(stop) else {
                return Ok(false);
            };
            snapshot(db, &header, candidate, stop)?
        };
        let Some(log) = log else { return Ok(false) };
        if stop.load(Ordering::Acquire) {
            return Ok(false);
        }
        let Some(mut archived) = publish(&self.directory, candidate.head, &log)? else {
            return Ok(false);
        };
        drop(log);
        // The same reader used by warming must accept the durable file before
        // a locator can replace the only inline copy of the event bodies.
        archived.locator.read(
            &self.directory,
            &header,
            candidate.inherited as u64,
            candidate.events as u64,
        )?;

        let Some(_writing) = self.maintenance.write_until_stopped(stop) else {
            return Ok(false);
        };
        let mut failure = self.failure.lock().unwrap();
        if let Some(error) = *failure {
            return Err(error.into());
        }
        if stop.load(Ordering::Acquire) || self.writers.lock().unwrap().contains_key(&id) {
            return Ok(false);
        }
        let mut lease = StoreWriteLease::acquire(&self.database, &self.root, &header)?;
        let result = (|| -> Result<bool> {
            if stop.load(Ordering::Acquire) {
                return Ok(false);
            }
            if self.file != same_file::Handle::from_path(&self.database)? {
                return Err("SQLite Session database changed during archive".into());
            }
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let operation: Result<bool> = (|| {
                let recorded = tx.execute(
                    SqlFile::ColdRecord.text()?,
                    params![
                        archived.locator.uuid,
                        archived.locator.digest,
                        archived.locator.bytes,
                        candidate.id,
                        candidate.head,
                        candidate.events,
                        candidate.opened_at,
                    ],
                )?;
                if recorded == 0 {
                    return Ok(false);
                }
                let evicted = tx.execute(SqlFile::ColdEvict.text()?, [candidate.head])?;
                if evicted as u64 != candidate.events as u64 {
                    return Err(port::EVICTION_CHANGED.into());
                }
                Ok(true)
            })();
            match operation {
                Ok(true) => {
                    // A failed COMMIT may already have published the locator.
                    archived.keep = true;
                    if let Err(error) = tx.commit() {
                        *failure = Some(write::UNKNOWN_COMMIT);
                        return Err(format!("{}: {error}", write::UNKNOWN_COMMIT).into());
                    }
                    Ok(true)
                }
                result => {
                    if !tx.is_autocommit() {
                        if let Err(error) = tx.rollback() {
                            archived.keep = true;
                            *failure = Some(write::UNKNOWN_COMMIT);
                            return Err(format!("{}: {error}", write::UNKNOWN_COMMIT).into());
                        }
                    }
                    result
                }
            }
        })();
        match (result, lease.release()) {
            (result, Ok(())) => result,
            (Ok(_), Err(cleanup)) => Err(cleanup.into()),
            (Err(error), Err(cleanup)) => {
                Err(format!("SQLite archive and lease release failed: {error}; {cleanup}").into())
            }
        }
    }
}

fn candidates(db: &Connection, after: i64, cutoff: i64) -> Result<Vec<Candidate>> {
    let mut query = db.prepare_cached(SqlFile::ColdCandidates.text()?)?;
    let mut rows = query.query(params![after, cutoff, cutoff, port::ARCHIVE_BATCH])?;
    let mut batch = Vec::new();
    while let Some(row) = rows.next()? {
        batch.push(Candidate {
            key: count(row.get("session_key")?)?,
            id: row.get("session_id")?,
            raw_header: row.get("header")?,
            head: count(row.get("head_segment_id")?)?,
            inherited: count(row.get("inherited_count")?)?,
            events: count(row.get("event_count")?)?,
            opened_at: count(row.get("last_opened_at")?)?,
        });
    }
    Ok(batch)
}

fn write_line(log: &mut Vec<u8>, entry: &Fields) -> Result<bool> {
    let line = serde_json::to_vec(entry)?;
    if log.len().saturating_add(line.len()).saturating_add(1) > MAX_ARCHIVE_BYTES {
        return Ok(false);
    }
    log.extend(line);
    log.push(b'\n');
    Ok(true)
}

fn snapshot(
    db: &mut Connection,
    header: &Header,
    candidate: &Candidate,
    stop: &AtomicBool,
) -> Result<Option<Vec<u8>>> {
    let tx = db.transaction()?;
    if archive::locate(&tx, &candidate.id)?.is_some() {
        return Ok(None);
    }
    let mut log = Vec::new();
    let mut metadata: Fields = serde_json::from_str(&serde_json::to_string(header)?)?;
    if header.seeded {
        metadata.insert(
            "inheritedEventCount".into(),
            serde_json::value::to_raw_value(&candidate.inherited)?,
        );
    }
    if !write_line(&mut log, &metadata)? {
        return Ok(None);
    }
    let mut replay = Replay::default();
    {
        let mut q = tx.prepare_cached(SqlFile::StoreEventsInRange.text()?)?;
        let mut rows = q.query(params![candidate.head, 0, candidate.events])?;
        let mut expected = 0;
        while let Some(row) = rows.next()? {
            if stop.load(Ordering::Acquire) {
                return Ok(None);
            }
            if row.get::<_, i64>("seq")? != expected {
                return Ok(None);
            }
            let entry = row::decode(row)?;
            if !write_line(&mut log, &entry)? {
                return Ok(None);
            }
            replay.logical(entry)?;
            expected += 1;
        }
        if expected != candidate.events {
            return Ok(None);
        }
    }
    replay.finish_sqlite(
        header.seeded,
        candidate.inherited as u64,
        candidate.events as u64,
    )?;
    tx.commit()?;
    Ok(Some(log))
}

fn publish(directory: &Path, segment: i64, log: &[u8]) -> Result<Option<Published>> {
    write::durable_directory(directory)?;
    let uuid = uuid::Uuid::new_v4().to_string();
    let path = directory.join(format!("{uuid}.jsonl.zst"));
    let mut staging = tempfile::Builder::new()
        .prefix(&uuid)
        .suffix(".tmp")
        .tempfile_in(directory)?;
    {
        let mut encoder =
            zstd::stream::Encoder::new(staging.as_file_mut(), port::ARCHIVE_COMPRESSION)?;
        encoder.include_checksum(port::ARCHIVE_CHECKSUM)?;
        encoder.set_pledged_src_size(Some(log.len() as u64))?;
        encoder.write_all(log)?;
        encoder.finish()?;
    }
    let bytes = staging.as_file().metadata()?.len();
    if bytes == 0 || bytes > MAX_COMPRESSED_BYTES as u64 {
        return Ok(None);
    }
    staging.as_file().sync_all()?;
    let staging = staging.into_temp_path();
    let digest = super::sha256(&fs::read(&staging)?);
    write::publish_new(&staging, &path)?;
    let archive = Published {
        path,
        locator: Locator {
            uuid,
            segment,
            digest,
            bytes: bytes as usize,
        },
        keep: false,
    };
    #[cfg(not(windows))]
    fs::File::open(directory)?.sync_all()?;
    Ok(Some(archive))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session_files::{Encoding, SessionReader, SessionStore},
        session_sql::{EVENT_CODEC_COLD, SQLITE_SESSION_FORMAT_VERSION},
        sqlite_sessions::ForkSource,
    };
    use rusqlite::types::Value;

    const EVENT: &str = r#"{"seq":0,"time":50,"type":"job/registered","data":{"jobId":"cold-case","owner":"root","kind":"job","label":"record","startedAt":50}}"#;

    fn fixture() -> (tempfile::TempDir, SqliteSessions, Header) {
        let temp = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: temp.path().into(),
                encoding: Encoding::Zstd,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        let header = sqlite_header(&format!(
            r#"{{"id":"root","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":50,"isSeeded":false}}"#
        ))
        .unwrap();
        (temp, store, header)
    }

    fn maintenance(store: &SqliteSessions) -> ColdMaintenance {
        ColdMaintenance {
            database: store.database.clone(),
            root: store.files.root.clone(),
            directory: store.database.with_extension("sqlite.cold"),
            file: same_file::Handle::from_path(&store.database).unwrap(),
            age: 0,
            writers: store.writers.clone(),
            failure: store.write_failure.clone(),
            maintenance: store.maintenance.clone(),
        }
    }

    fn contents(db: &Connection) -> (i64, Value) {
        db.query_row("SELECT codec, data FROM events", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap()
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite cold archive round-trip is verified on Windows"
    )]
    fn published_archive_round_trips_before_inline_data_is_evicted() {
        let (_temp, store, header) = fixture();
        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[EVENT.into()]).unwrap();
        let mut db = store.open().unwrap().unwrap();
        let original = contents(&db);
        let mut batch = candidates(&db, 0, 100).unwrap();
        assert_eq!(batch.len(), 1);
        let candidate = batch.pop().unwrap();
        let maintenance = maintenance(&store);
        let stop = AtomicBool::new(false);
        assert!(!maintenance.archive(&mut db, &candidate, &stop).unwrap());
        assert_eq!(contents(&db), original);
        drop(writer);

        assert!(maintenance.archive(&mut db, &candidate, &stop).unwrap());
        assert_eq!(contents(&db), (EVENT_CODEC_COLD, Value::Blob(Vec::new())));
        let locator = archive::locate(&db, "root").unwrap().unwrap();
        let archived = maintenance
            .directory
            .join(format!("{}.jsonl.zst", locator.uuid));
        assert!(archived.is_file());
        assert!(store.read_history(&header).is_ok());
        assert_eq!(contents(&db), original);
        assert!(!archived.exists());
        assert!(archive::locate(&db, "root").unwrap().is_none());
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite cold archive rollback is verified on Windows"
    )]
    fn failed_eviction_rolls_back_locator_and_retains_inline_payload() {
        let (_temp, store, header) = fixture();
        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[EVENT.into()]).unwrap();
        drop(writer);
        let mut db = store.open().unwrap().unwrap();
        let before = contents(&db);
        db.execute_batch(
            "CREATE TEMP TRIGGER refuse_eviction BEFORE UPDATE OF codec ON events BEGIN SELECT RAISE(ABORT, 'fixture'); END;"
        ).unwrap();
        let candidate = candidates(&db, 0, 100).unwrap().pop().unwrap();
        let maintenance = maintenance(&store);
        assert!(maintenance
            .archive(&mut db, &candidate, &AtomicBool::new(false))
            .is_err());
        assert_eq!(contents(&db), before);
        assert!(archive::locate(&db, "root").unwrap().is_none());
        assert_eq!(fs::read_dir(&maintenance.directory).unwrap().count(), 0);
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite cold archive selection is verified on Windows"
    )]
    fn stale_candidate_does_not_evict_a_later_append() {
        let (_temp, store, header) = fixture();
        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[EVENT.into()]).unwrap();
        drop(writer);
        let mut db = store.open().unwrap().unwrap();
        let old = candidates(&db, 0, 100).unwrap().pop().unwrap();
        let writer = store.open_existing_writer(&header).unwrap().unwrap();
        writer
            .append_batch(&[EVENT.replace("\"seq\":0", "\"seq\":1")])
            .unwrap();
        drop(writer);
        let maintenance = maintenance(&store);
        assert!(!maintenance
            .archive(&mut db, &old, &AtomicBool::new(false))
            .unwrap());
        assert!(archive::locate(&db, "root").unwrap().is_none());
        let count = db
            .query_row(
                "SELECT count(*) FROM events WHERE codec != 254",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "SQLite cold archive selection is verified on Windows"
    )]
    fn parent_shared_by_a_fork_is_not_selected_for_archive() {
        let (_temp, store, root) = fixture();
        let writer = store.create_pending(&root, None).unwrap();
        let history = [EVENT.into()];
        writer.append_batch(&history).unwrap();
        let mut child = root.clone();
        child.id = WireText::from("child");
        child.parent = Some(root.id.clone());
        let fork = store
            .create_fork(
                &child,
                None,
                ForkSource {
                    session_id: &root.id,
                    end_seq: 1,
                    events: &history,
                },
            )
            .unwrap();
        drop(writer);
        drop(fork);
        let db = store.open().unwrap().unwrap();
        assert!(candidates(&db, 0, 100).unwrap().is_empty());
    }
}
