//! A provider-wide queue for prepared batches. Each Session still owns its lease.
use super::*;
use serde_json::value::RawValue;
use std::{
    collections::{HashSet, VecDeque},
    sync::mpsc,
    thread,
    time::Duration,
};

pub(super) enum Batch {
    Events(Vec<Encoded>),
    Journal { json: Box<RawValue>, time: u64 },
}

impl Batch {
    fn len(&self) -> usize {
        match self {
            Self::Events(events) => events.len(),
            Self::Journal { .. } => 1,
        }
    }

    fn write(&self, target: &WriterCore, db: &Connection, meta: &Metadata) -> Result<()> {
        match self {
            Self::Events(events) => target.insert(db, meta, events),
            Self::Journal { json, time } => {
                let text = materialize_job_record(json, meta.count, *time)?;
                let encoded = Encoded::read(&text, target.encoding)?;
                target.insert(db, meta, &[encoded])
            }
        }
    }
}

struct Request {
    target: Arc<WriterCore>,
    batch: Batch,
    answer: mpsc::Sender<Result<()>>,
}

#[derive(Default)]
struct Queue {
    pending: VecDeque<Request>,
    draining: bool,
}

#[derive(Default)]
pub(in crate::sqlite_sessions) struct CommitQueue {
    queue: Mutex<Queue>,
}

impl CommitQueue {
    pub(super) fn submit(self: &Arc<Self>, target: Arc<WriterCore>, batch: Batch) -> Result<()> {
        let (answer, result) = mpsc::channel();
        {
            let mut queue = self.queue.lock().unwrap();
            queue.pending.push_back(Request {
                target,
                batch,
                answer,
            });
            if !queue.draining {
                queue.draining = true;
                let commits = self.clone();
                if let Err(failure) = thread::Builder::new()
                    .name("SQLite Session commits".into())
                    .spawn(move || commits.drain())
                {
                    queue.draining = false;
                    queue.pending.clear();
                    return Err(failure.into());
                }
            }
        }
        result
            .recv()
            .map_err(|_| "SQLite Session commit worker stopped")?
    }

    fn drain(self: Arc<Self>) {
        let mut cleanup = DrainCleanup {
            commits: &self,
            active: true,
        };
        loop {
            // Yield the current admission turn before selecting a shared transaction.
            thread::sleep(Duration::from_millis(1));
            let group = {
                let mut queue = self.queue.lock().unwrap();
                if queue.pending.is_empty() {
                    queue.draining = false;
                    cleanup.active = false;
                    return;
                }
                let count =
                    port::commit_group_count(queue.pending.iter().map(|entry| entry.batch.len()));
                queue.pending.drain(..count).collect::<Vec<_>>()
            };
            match commit(&group) {
                Ok(results) => {
                    for (request, result) in group.into_iter().zip(results) {
                        let _ = request.answer.send(result);
                    }
                }
                Err(error) => {
                    let error = super::super::reader_error(error);
                    for request in group {
                        let _ = request.answer.send(Err(error.clone().into()));
                    }
                }
            }
        }
    }
}

struct DrainCleanup<'a> {
    commits: &'a CommitQueue,
    active: bool,
}

impl Drop for DrainCleanup<'_> {
    fn drop(&mut self) {
        if self.active {
            let mut queue = self
                .commits
                .queue
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            queue.draining = false;
            queue.pending.clear();
        }
    }
}

fn commit(group: &[Request]) -> Result<Vec<Result<()>>> {
    let first = &group[0].target;
    let _writing = first.maintenance.write();
    let mut health = first
        .provider_failure
        .lock()
        .map_err(|_| "SQLite Session provider failed")?;
    if let Some(error) = *health {
        return Err(error.into());
    }
    let mut db = first
        .db
        .lock()
        .map_err(|_| "SQLite Session connection failed")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let results = run_savepoints(&tx, &first.file, group);
    let results = match results {
        Ok(results) => results,
        Err(operation) => {
            if !tx.is_autocommit() {
                if let Err(rollback) = tx.rollback() {
                    *health = Some(UNKNOWN_COMMIT);
                    return Err(format!(
                        "{UNKNOWN_COMMIT}: {operation}; rollback failed: {rollback}"
                    )
                    .into());
                }
            }
            return Err(operation);
        }
    };
    if let Err(error) = tx.commit() {
        *health = Some(UNKNOWN_COMMIT);
        return Err(format!("{UNKNOWN_COMMIT}: {error}").into());
    }
    Ok(group
        .iter()
        .zip(results)
        .map(|(request, saved)| saved.and_then(|()| request.target.after_commit()))
        .collect())
}

fn run_savepoints(
    db: &Connection,
    identity: &same_file::Handle,
    group: &[Request],
) -> Result<Vec<Result<()>>> {
    let mut created = HashSet::new();
    let mut results = Vec::with_capacity(group.len());
    for request in group {
        db.execute_batch("SAVEPOINT batch")?;
        let target = &request.target;
        let key = Arc::as_ptr(target);
        let result = (|| {
            if &target.file != identity {
                return Err("SQLite Session database changed before grouped write".into());
            }
            target.check_write(None)?;
            let pending = if created.contains(&key) {
                None
            } else {
                target.state.lock().unwrap().pending.clone()
            };
            let meta = target.write_metadata(db, pending.as_ref(), None)?;
            request.batch.write(target, db, &meta)?;
            Ok(pending.is_some())
        })();
        match result {
            Ok(was_pending) => {
                db.execute_batch("RELEASE batch")?;
                if was_pending {
                    created.insert(key);
                }
                results.push(Ok(()));
            }
            Err(error) => {
                if db.is_autocommit() {
                    return Err(error);
                }
                db.execute_batch("ROLLBACK TO batch; RELEASE batch")
                    .map_err(|rollback| {
                        format!(
                            "SQLite batch and its savepoint rollback failed: {error}; {rollback}"
                        )
                    })?;
                results.push(Err(error));
            }
        }
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{session_files::SessionStore, session_sql::SQLITE_SESSION_FORMAT_VERSION};

    fn store() -> (tempfile::TempDir, SqliteSessions) {
        let root = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: root.path().into(),
                encoding: Encoding::Plain,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        (root, store)
    }

    fn pending(store: &SqliteSessions, id: &str) -> SqliteSessionWriter {
        let header = sqlite_header(&format!(
            r#"{{"id":"{id}","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":50,"isSeeded":false}}"#
        ))
        .unwrap();
        let (head, reservation) = store.reserve_head(&header, None).unwrap();
        store.first_writer(&head, reservation).unwrap()
    }

    fn produce(
        writer: &SqliteSessionWriter,
        seq: u64,
        name: &str,
    ) -> (Request, mpsc::Receiver<Result<()>>) {
        let record = serde_json::json!({"type":name, "seq":seq, "time":50, "data":{}});
        let (answer, result) = mpsc::channel();
        let batch = vec![Encoded::read(&record.to_string(), writer.core.encoding).unwrap()];
        (
            Request {
                target: writer.core.clone(),
                batch: Batch::Events(batch),
                answer,
            },
            result,
        )
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite group commit is verified on Windows")]
    fn savepoint_rejects_one_pending_root_and_commits_other_ready_sessions() {
        let (_root, store) = store();
        let a = pending(&store, "session-a");
        let b = pending(&store, "session-b");
        let c = pending(&store, "session-c");
        let input = [
            produce(&a, 0, "job/registered"),
            produce(&b, 1, "job/registered"),
            produce(&a, 1, "job/settled"),
            produce(&c, 0, "job/registered"),
        ];
        let (entries, answers): (Vec<_>, Vec<_>) = input.into_iter().unzip();
        let queue = Arc::new(CommitQueue {
            queue: Mutex::new(Queue {
                pending: entries.into(),
                draining: true,
            }),
        });
        queue.drain();
        let saved = answers
            .into_iter()
            .map(|answer| answer.recv().unwrap())
            .collect::<Vec<_>>();
        assert!(saved[0].is_ok());
        assert!(
            matches!(&saved[1], Err(error) if error.to_string().contains("append seq mismatch"))
        );
        assert!(saved[2].is_ok());
        assert!(saved[3].is_ok());
        assert!(store
            .stat_sqlite(&WireText::from("session-b"))
            .unwrap()
            .is_none());
        assert!(!store
            .directory
            .join(marker_name(&WireText::from("session-b")))
            .exists());
        for (id, count) in [("session-a", 2), ("session-c", 1)] {
            let id = WireText::from(id);
            assert_eq!(
                store.stat_sqlite(&id).unwrap().unwrap().event_count,
                Some(count)
            );
            assert!(store.directory.join(marker_name(&id)).is_file());
        }
        b.append_batch(&[r#"{"type":"job/registered","seq":0,"time":50,"data":{}}"#.into()])
            .unwrap();
        assert_eq!(
            store
                .stat_sqlite(&WireText::from("session-b"))
                .unwrap()
                .unwrap()
                .event_count,
            Some(1)
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite group commit is verified on Windows")]
    fn sql_rollback_rejects_every_batch_without_publishing_a_route() {
        let (_root, store) = store();
        let a = pending(&store, "session-a");
        let b = pending(&store, "session-b");
        a.core.db.lock().unwrap().execute_batch(
            "CREATE TEMP TRIGGER reject_group BEFORE INSERT ON events WHEN NEW.type='job/settled'
             BEGIN SELECT RAISE(ROLLBACK, 'group fixture'); END;",
        ).unwrap();
        let (first, _) = produce(&a, 0, "job/registered");
        let (second, _) = produce(&b, 0, "job/settled");
        assert!(
            matches!(commit(&[first,second]), Err(error) if error.to_string().contains("group fixture"))
        );
        for id in ["session-a", "session-b"] {
            let id = WireText::from(id);
            assert!(store.stat_sqlite(&id).unwrap().is_none());
            assert!(!store.directory.join(marker_name(&id)).exists());
        }
        assert!(port::commit_group_count([512, 512, 1].into_iter()) == 2);
        assert!(port::commit_group_count([1025, 1].into_iter()) == 1);
    }
}
