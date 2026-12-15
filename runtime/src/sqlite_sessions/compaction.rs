//! Explicit space reclamation on an isolated connection.
use super::{Result, SqliteSessions};
use crate::session_sql::{SqlFile, APPLICATION_ID, SCHEMA_VERSION};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::{
    fs, io,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex,
    },
    time::Duration,
};
use tokio::sync::watch;

#[path = "compaction_contract.rs"]
mod port;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStorageCompaction {
    pub before_bytes: u64,
    pub after_bytes: u64,
    pub checkpoint_pending: bool,
}

#[derive(Clone, Debug)]
pub enum CompactionError {
    NotReady,
    Locked,
    StorageUnavailable(&'static str),
    Failed(String),
}

impl CompactionError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotReady => "SESSION_STORAGE_NOT_READY",
            Self::Locked => "SESSION_STORAGE_LOCKED",
            Self::StorageUnavailable(_) => "SESSION_STORAGE_UNKNOWN",
            Self::Failed(_) => "SESSION_STORAGE_COMPACTION_FAILED",
        }
    }
}

impl std::fmt::Display for CompactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotReady => f.write_str(port::NOT_READY),
            Self::Locked => f.write_str(port::LOCKED),
            Self::StorageUnavailable(failure) => f.write_str(failure),
            Self::Failed(cause) => write!(f, "{}: {cause}", port::FAILED),
        }
    }
}
impl std::error::Error for CompactionError {}

type Outcome = std::result::Result<SessionStorageCompaction, CompactionError>;

struct Flight(watch::Sender<Option<Outcome>>);

impl Flight {
    async fn join(&self) -> Outcome {
        let mut result = self.0.subscribe();
        let completed = result
            .wait_for(Option::is_some)
            .await
            .map_err(|error| CompactionError::Failed(error.to_string()))?
            .clone();
        completed.expect("completion is published")
    }
}

#[derive(Default)]
struct State {
    mutating: usize,
    flight: Option<Arc<Flight>>,
}

#[derive(Default)]
pub(super) struct Gate {
    state: Mutex<State>,
    changed: Condvar,
}

pub(super) struct WritePermit<'a>(&'a Gate);

impl Drop for WritePermit<'_> {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap();
        state.mutating -= 1;
        if state.mutating == 0 {
            self.0.changed.notify_all();
        }
    }
}

impl Gate {
    pub(super) fn write(&self) -> WritePermit<'_> {
        let mut state = self.state.lock().unwrap();
        while state.flight.is_some() {
            state = self.changed.wait(state).unwrap();
        }
        state.mutating += 1;
        WritePermit(self)
    }

    pub(super) fn write_until_stopped(&self, stop: &AtomicBool) -> Option<WritePermit<'_>> {
        let mut state = self.state.lock().unwrap();
        loop {
            if stop.load(Ordering::Acquire) {
                return None;
            }
            if state.flight.is_none() {
                state.mutating += 1;
                return Some(WritePermit(self));
            }
            state = self
                .changed
                .wait_timeout(state, Duration::from_millis(50))
                .unwrap()
                .0;
        }
    }

    fn current(&self) -> Option<Arc<Flight>> {
        self.state.lock().unwrap().flight.clone()
    }

    fn reserve(&self) -> (Arc<Flight>, bool) {
        let mut state = self.state.lock().unwrap();
        if let Some(running) = &state.flight {
            return (running.clone(), false);
        }
        let operation = Arc::new(Flight(watch::channel(None).0));
        state.flight = Some(operation.clone());
        (operation, true)
    }

    fn finish(&self, operation: &Flight, outcome: Outcome) {
        let mut state = self.state.lock().unwrap();
        operation.0.send_replace(Some(outcome));
        state.flight = None;
        self.changed.notify_all();
    }

    fn wait_for_writes(&self) {
        let mut state = self.state.lock().unwrap();
        while state.mutating > 0 {
            state = self.changed.wait(state).unwrap();
        }
    }
}

impl SqliteSessions {
    /// Reclaims pages in an already initialized provider. Concurrent callers
    /// share one result, and abandoning a caller does not cancel the rewrite.
    pub async fn compact_storage(&self) -> Outcome {
        if let Some(running) = self.maintenance.current() {
            return running.join().await;
        }
        if let Some(failure) = *self.write_failure.lock().unwrap() {
            return Err(CompactionError::StorageUnavailable(failure));
        }
        let identity = {
            let ready = self.initialized.lock().unwrap();
            let worker = ready.as_ref().ok_or(CompactionError::NotReady)?;
            let identity = same_file::Handle::from_path(&self.database)
                .map_err(|error| CompactionError::Failed(error.to_string()))?;
            if worker.file != identity {
                return Err(CompactionError::Failed(port::IDENTITY_CHANGED.into()));
            }
            identity
        };
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|error| CompactionError::Failed(error.to_string()))?;
        let (operation, start) = self.maintenance.reserve();
        if start {
            let gate = self.maintenance.clone();
            let task = operation.clone();
            let path = self.database.clone();
            let provider = self.write_failure.clone();
            runtime.spawn_blocking(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    gate.wait_for_writes();
                    if let Some(failure) = *provider.lock().unwrap() {
                        return Err(CompactionError::StorageUnavailable(failure));
                    }
                    compact(&path, &identity).map_err(classify)
                }))
                .unwrap_or_else(|_| {
                    Err(CompactionError::Failed(
                        "SQLite compaction worker panicked".into(),
                    ))
                });
                gate.finish(&task, result);
            });
        }
        operation.join().await
    }
}

#[derive(Debug)]
struct Blocked;

impl std::fmt::Display for Blocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(port::LOCKED)
    }
}
impl std::error::Error for Blocked {}

fn classify(error: Box<dyn std::error::Error + Send + Sync>) -> CompactionError {
    if error.is::<Blocked>()
        || error
            .downcast_ref::<rusqlite::Error>()
            .is_some_and(port::is_busy)
    {
        CompactionError::Locked
    } else {
        CompactionError::Failed(error.to_string())
    }
}

fn storage_bytes(path: &Path) -> Result<u64> {
    let before = fs::metadata(path)?.len();
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    let journal = match fs::metadata(wal) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => return Err(error.into()),
    };
    Ok(before
        .checked_add(journal)
        .ok_or("SQLite storage byte count overflow")?)
}

fn compact(path: &Path, identity: &same_file::Handle) -> Result<SessionStorageCompaction> {
    let before_bytes = storage_bytes(path)?;
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(Duration::from_millis(port::BUSY_TIMEOUT_MS))?;
    if same_file::Handle::from_path(path)? != *identity
        || db.pragma_query_value(None, "application_id", |row| row.get::<_, i64>(0))?
            != APPLICATION_ID
        || db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?
            != SCHEMA_VERSION
    {
        return Err(port::IDENTITY_CHANGED.into());
    }
    db.execute_batch("PRAGMA synchronous=FULL")?;
    let checkpoint = || -> Result<bool> {
        Ok(db
            .prepare_cached(SqlFile::StoreCheckpoint.text()?)?
            .query_row([], |row| row.get::<_, i64>("busy"))?
            != 0)
    };
    if checkpoint()? {
        return Err(Blocked.into());
    }
    db.execute_batch(SqlFile::StoreVacuum.text()?)?;
    let checkpoint_pending = checkpoint()?;
    Ok(SessionStorageCompaction {
        before_bytes,
        after_bytes: storage_bytes(path)?,
        checkpoint_pending,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session_files::{sqlite_header, Encoding, Header, SessionStore},
        session_sql::SQLITE_SESSION_FORMAT_VERSION,
    };
    use std::future::Future;

    fn fixture() -> (tempfile::TempDir, SqliteSessions, Header) {
        let temp = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: temp.path().into(),
                encoding: Encoding::Plain,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        let header = sqlite_header(&format!(
            r#"{{"id":"compact-fixture","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":10,"isSeeded":false}}"#
        ))
        .unwrap();
        (temp, store, header)
    }

    fn event(seq: u64) -> String {
        format!(
            r#"{{"seq":{seq},"time":50,"type":"job/registered","data":{{"jobId":"test","owner":"compact-fixture","kind":"test","label":"test","startedAt":50}}}}"#
        )
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "SQLite compaction is verified on Windows")]
    async fn compaction_needs_a_ready_store_and_reclaims_pages_without_losing_sessions() {
        let (_temp, store, header) = fixture();
        let error = store.compact_storage().await.unwrap_err();
        assert_eq!(error.code(), "SESSION_STORAGE_NOT_READY");
        assert!(!store.database.exists());

        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[event(0)]).unwrap();
        drop(writer);
        let db = store.open().unwrap().unwrap();
        db.execute_batch(
            "CREATE TABLE temporary_contents (data BLOB);
             INSERT INTO temporary_contents VALUES (zeroblob(4194304));
             DROP TABLE temporary_contents;",
        )
        .unwrap();
        drop(db);
        let compacted = store.compact_storage().await.unwrap();
        assert!(compacted.after_bytes < compacted.before_bytes);
        assert!(!compacted.checkpoint_pending);
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(1)
        );
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "SQLite compaction is verified on Windows")]
    async fn reader_blocks_initial_checkpoint_without_poisoning_the_provider() {
        let (_temp, store, header) = fixture();
        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[event(0)]).unwrap();
        let reader = store.open().unwrap().unwrap();
        reader.execute_batch("BEGIN").unwrap();
        let old = reader
            .query_row("SELECT count(*) FROM events", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        assert_eq!(old, 1);
        writer.append_batch(&[event(1)]).unwrap();
        assert_eq!(
            store.compact_storage().await.unwrap_err().code(),
            "SESSION_STORAGE_LOCKED"
        );
        reader.execute_batch("ROLLBACK").unwrap();
        assert!(!store.compact_storage().await.unwrap().checkpoint_pending);
        writer.append_batch(&[event(2)]).unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(3)
        );
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "SQLite compaction is verified on Windows")]
    async fn callers_share_the_run_and_later_writes_wait_for_the_barrier() {
        let (_temp, store, header) = fixture();
        let writer = store.create_pending(&header, None).unwrap();
        writer.append_batch(&[event(0)]).unwrap();
        let gate = store.maintenance.clone();
        let permit = gate.write();
        let owner = store.clone();
        let first = tokio::spawn(async move { owner.compact_storage().await });
        tokio::time::timeout(Duration::from_secs(5), async {
            while gate.current().is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        let mut joined = std::pin::pin!(store.compact_storage());
        std::future::poll_fn(|cx| {
            assert!(joined.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        let (started, notice) = tokio::sync::oneshot::channel();
        let later = tokio::task::spawn_blocking(move || {
            let _ = started.send(());
            writer.append_batch(&[event(1)])
        });
        notice.await.unwrap();
        assert!(!later.is_finished());

        drop(permit);
        let compacted = first.await.unwrap().unwrap();
        assert_eq!(joined.await.unwrap(), compacted);
        later.await.unwrap().unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(2)
        );
    }
}
