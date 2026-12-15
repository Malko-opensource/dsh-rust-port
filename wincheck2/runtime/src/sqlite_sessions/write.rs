//! Lazy root creation and transactional appends under SQLite Session ownership.
use super::{archive, derived, marker_name, parse_marker, row, Metadata, Segment, SqliteSessions};
use crate::{
    local_jobs::{JobJournalEntry, SessionJobJournal},
    session_files::{sqlite_header, Encoding, Header},
    session_lease::StoreWriteLease,
    session_sql::SqlFile,
    wire::WireText,
};
use port::{check_contiguous, check_inherited};
pub(super) const PUBLICATION: &str = port::PUBLICATION;
pub(super) const UNKNOWN_COMMIT: &str = port::UNKNOWN_COMMIT;
use rusqlite::{params, types::Value, Connection, TransactionBehavior};
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, Weak,
    },
    time::{SystemTime, UNIX_EPOCH},
};

#[path = "group.rs"]
mod group;
use group::Batch;
pub(super) use group::CommitQueue;

#[path = "fork.rs"]
mod fork;
use fork::ForkLink;
pub use fork::ForkSource;

#[path = "write_contract.rs"]
mod port;

use super::Result;

struct Encoded {
    event: row::Envelope,
    codec: i64,
    contents: Value,
}

impl Encoded {
    fn read(json: &str, encoding: Encoding) -> Result<Self> {
        let event = row::parse_envelope(json, None)?;
        let (codec, contents) = event.payload(encoding)?;
        Ok(Self {
            event,
            codec,
            contents,
        })
    }
}

struct State {
    failure: Option<&'static str>,
    routed: bool,
    pending: Option<NewHead>,
}

/// A live writer owns both original cross-process leases for its lifetime.
pub struct SqliteSessionWriter {
    core: Arc<WriterCore>,
    commits: Arc<CommitQueue>,
    _lease: StoreWriteLease,
}

struct WriterCore {
    db: Mutex<Connection>,
    state: Mutex<State>,
    header: Header,
    id: String,
    encoding: Encoding,
    directory: PathBuf,
    database: PathBuf,
    file: same_file::Handle,
    reservation: Arc<Reservation>,
    provider_failure: Arc<Mutex<Option<&'static str>>>,
    maintenance: Arc<super::compaction::Gate>,
    touch_enabled: bool,
}

#[derive(Clone)]
pub(super) struct NewHead {
    uuid: String,
    header: Header,
    inherited: i64,
}

pub(super) struct PendingEntry {
    head: NewHead,
    writer: Weak<PendingInner>,
}

pub(super) type Writers = Arc<Mutex<HashMap<WireText, Option<PendingEntry>>>>;

struct Reservation {
    writers: Writers,
    id: WireText,
}

impl Reservation {
    fn pending(&self, head: NewHead, writer: Weak<PendingInner>) {
        *self
            .writers
            .lock()
            .unwrap()
            .get_mut(&self.id)
            .expect("the writer is reserved") = Some(PendingEntry { head, writer });
    }

    fn materialized(&self) {
        if let Some(status) = self.writers.lock().unwrap().get_mut(&self.id) {
            *status = None;
        }
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.writers.lock().unwrap().remove(&self.id);
    }
}

pub struct SqliteSessionStatus {
    pub header: Header,
    pub revision: String,
    pub event_count: Option<u64>,
}

/// An unused create has no database or artifact lease until the first append or flush.
pub struct PendingSqliteSession(Arc<PendingInner>);

struct PendingInner {
    store: SqliteSessions,
    head: NewHead,
    writer: Mutex<Option<SqliteSessionWriter>>,
    reservation: Arc<Reservation>,
    closed: AtomicBool,
}

fn already_exists(id: &WireText) -> crate::error_classes::NativeError {
    crate::error_classes::port_errors_9433e41f428d::SessionAlreadyExistsError(id)
}

fn metadata(db: &Connection, id: &str) -> Result<Option<Metadata>> {
    let mut query = db.prepare_cached(SqlFile::StoreSessionById.text()?)?;
    let mut rows = query.query([id])?;
    rows.next()?.map(Metadata::from_row).transpose()
}

fn check_header(meta: &Metadata, expected: &Header) -> Result<()> {
    let stored = sqlite_header(&meta.text)?;
    meta.check(&stored)?;
    if stored != *expected {
        return Err("Session header changed during open".into());
    }
    Ok(())
}

impl SqliteSessions {
    pub fn create_pending(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> std::result::Result<PendingSqliteSession, String> {
        self.reserve_new(header, inherited_count)
            .map_err(super::reader_error)
    }

    fn reserve_new(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> Result<PendingSqliteSession> {
        let (head, reservation) = self.reserve_head(header, inherited_count)?;
        let writer = Arc::new(PendingInner {
            store: self.clone(),
            head,
            writer: Mutex::new(None),
            reservation,
            closed: AtomicBool::new(false),
        });
        writer
            .reservation
            .pending(writer.head.clone(), Arc::downgrade(&writer));
        Ok(PendingSqliteSession(writer))
    }

    fn reserve_head(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> Result<(NewHead, Arc<Reservation>)> {
        let inherited = check_inherited(header.seeded, inherited_count)?;
        let materialized = sqlite_header(&serde_json::to_string(header)?)?;
        if materialized != *header {
            return Err("invalid SQLite Session header".into());
        }
        let head = NewHead {
            uuid: uuid::Uuid::new_v4().to_string(),
            header: materialized,
            inherited,
        };
        let reservation = self.reserve_writer(&header.id, true)?;
        if self.header_for_id(&header.id)?.is_some() {
            return Err(already_exists(&header.id).into());
        }
        self.assert_creation_route(&header.id)?;
        Ok((head, reservation))
    }

    pub fn stat_sqlite(
        &self,
        id: &WireText,
    ) -> std::result::Result<Option<SqliteSessionStatus>, String> {
        self.session_status(id).map_err(super::reader_error)
    }

    fn session_status(&self, id: &WireText) -> Result<Option<SqliteSessionStatus>> {
        if let Some(failure) = *self.write_failure.lock().unwrap() {
            return Err(failure.into());
        }
        if let Some(Some(entry)) = self.writers.lock().unwrap().get(id) {
            let head = &entry.head;
            return Ok(Some(SqliteSessionStatus {
                header: head.header.clone(),
                revision: format!("pending:{}", head.uuid),
                event_count: None,
            }));
        }
        let Some(db) = self.open()? else {
            return Ok(None);
        };
        let Some(meta) = metadata(&db, &String::from_utf16(&id.0)?)? else {
            return Ok(None);
        };
        let header = sqlite_header(&meta.text)?;
        meta.check(&header)?;
        Ok(Some(SqliteSessionStatus {
            header,
            revision: format!("{}:{}", meta.head_uuid, meta.count),
            event_count: Some(meta.count as u64),
        }))
    }

    fn reserve_writer(&self, id: &WireText, creating: bool) -> Result<Arc<Reservation>> {
        let mut writers = self
            .writers
            .lock()
            .map_err(|_| "SQLite Session ownership failed")?;
        if writers.contains_key(id) {
            return if creating {
                Err(already_exists(id).into())
            } else {
                Err(
                    crate::error_classes::port_errors_9433e41f428d::SessionAlreadyOwnedError(id)
                        .into(),
                )
            };
        }
        writers.insert(id.clone(), None);
        Ok(Arc::new(Reservation {
            writers: self.writers.clone(),
            id: id.clone(),
        }))
    }

    fn assert_creation_route(&self, id: &WireText) -> Result<()> {
        if let Some(failure) = *self.write_failure.lock().unwrap() {
            return Err(failure.into());
        }
        let marked = self.marker(id)?;
        self.assert_missing_route(false)?;
        if marked {
            return Err(already_exists(id).into());
        }
        Ok(())
    }

    fn first_writer(
        &self,
        head: &NewHead,
        reservation: Arc<Reservation>,
    ) -> Result<SqliteSessionWriter> {
        self.assert_creation_route(&head.header.id)?;
        let db = self.open_or_create()?;
        let file = self.connection_identity()?;
        let lease = StoreWriteLease::acquire(&self.database, &self.files.root, &head.header)?;
        if self.files.has_stored_jsonl(&head.header.id)? {
            return Err(already_exists(&head.header.id).into());
        }
        if file != same_file::Handle::from_path(&self.database)? {
            return Err("SQLite Session database changed during creation".into());
        }
        self.new_writer(
            db,
            file,
            lease,
            &head.header,
            Some(head.clone()),
            reservation,
        )
    }

    fn connection_identity(&self) -> Result<same_file::Handle> {
        let file = same_file::Handle::from_path(&self.database)?;
        if !self
            .initialized
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|worker| worker.file == file)
        {
            return Err("SQLite Session database changed during open".into());
        }
        Ok(file)
    }

    fn new_writer(
        &self,
        db: Connection,
        file: same_file::Handle,
        lease: StoreWriteLease,
        header: &Header,
        pending: Option<NewHead>,
        reservation: Arc<Reservation>,
    ) -> Result<SqliteSessionWriter> {
        Ok(SqliteSessionWriter {
            core: Arc::new(WriterCore {
                db: Mutex::new(db),
                state: Mutex::new(State {
                    failure: None,
                    routed: false,
                    pending,
                }),
                header: header.clone(),
                id: String::from_utf16(&header.id.0)?,
                encoding: self.files.encoding,
                directory: self.directory.clone(),
                database: self.database.clone(),
                file,
                provider_failure: self.write_failure.clone(),
                maintenance: self.maintenance.clone(),
                reservation,
                touch_enabled: self.touch_enabled,
            }),
            commits: self.commits.clone(),
            _lease: lease,
        })
    }

    /// SQLite routing or pending creation is decided by the provider. This path
    /// binds only a Session that already has a durable SQLite head.
    pub fn open_existing_writer(
        &self,
        header: &Header,
    ) -> std::result::Result<Option<SqliteSessionWriter>, String> {
        self.bind_writer(header).map_err(super::reader_error)
    }

    fn bind_writer(&self, header: &Header) -> Result<Option<SqliteSessionWriter>> {
        let id = String::from_utf16(&header.id.0)?;
        let marked = self.marker(&header.id)?;
        loop {
            let Some(mut db) = self.open()? else {
                return if marked {
                    Err(crate::error_classes::session_sites::missing_database().into())
                } else {
                    Ok(None)
                };
            };
            let file = self.connection_identity()?;
            let Some(meta) = metadata(&db, &id)? else {
                return if marked && self.marker(&header.id)? {
                    Err(crate::error_classes::session_sites::missing_session(&header.id).into())
                } else {
                    Ok(None)
                };
            };
            check_header(&meta, header)?;
            if let Some(locator) = archive::locate(&db, &id)? {
                self.warm(&mut db, header, &meta, locator)?;
                continue;
            }
            let reservation = self.reserve_writer(&header.id, false)?;
            let lease = StoreWriteLease::acquire(&self.database, &self.files.root, header)?;
            if file != same_file::Handle::from_path(&self.database)? {
                return Err("SQLite Session database changed during open".into());
            }
            if archive::locate(&db, &id)?.is_some() {
                drop(lease);
                continue;
            }
            self.touch(&db, &id)?;
            return self
                .new_writer(db, file, lease, header, None, reservation)
                .map(Some);
        }
    }
}

impl SqliteSessionWriter {
    pub(super) fn session_position(&self) -> std::result::Result<(WireText, i64), String> {
        let read = || -> Result<_> {
            let db = self
                .core
                .db
                .lock()
                .map_err(|_| "SQLite Session connection failed")?;
            let meta = metadata(&db, &self.core.id)?.ok_or("SQLite Session is no longer stored")?;
            check_header(&meta, &self.core.header)?;
            Ok((self.core.header.id.clone(), meta.count))
        };
        read().map_err(super::reader_error)
    }

    pub(super) fn release(mut self) -> std::result::Result<(), String> {
        self._lease.release().map_err(|error| error.to_string())
    }

    /// Append pre-materialized event envelopes without changing their sequence.
    pub fn append_batch(&self, batch: &[String]) -> std::result::Result<(), String> {
        self.append_encoded_batch(batch)
            .map_err(super::reader_error)
    }

    fn append_encoded_batch(&self, batch: &[String]) -> Result<()> {
        if batch.is_empty() {
            return Ok(());
        }
        let encoded = batch
            .iter()
            .map(|raw| Encoded::read(raw, self.core.encoding))
            .collect::<Result<Vec<_>>>()?;
        self.commits
            .submit(self.core.clone(), Batch::Events(encoded))
    }
}

impl WriterCore {
    fn transact(
        &self,
        fork: Option<&ForkLink>,
        write: impl FnOnce(&Connection, &Metadata) -> Result<()>,
    ) -> Result<()> {
        let _writing = self.maintenance.write();
        let mut provider_failure = self
            .provider_failure
            .lock()
            .map_err(|_| "SQLite Session provider failed")?;
        self.check_write(*provider_failure)?;
        let pending = self.state.lock().unwrap().pending.clone();
        let mut db = self
            .db
            .lock()
            .map_err(|_| "SQLite Session connection failed")?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let operation = (|| write(&tx, &self.write_metadata(&tx, pending.as_ref(), fork)?))();
        if let Err(error) = operation {
            if !tx.is_autocommit() {
                if let Err(rollback) = tx.rollback() {
                    *provider_failure = Some(UNKNOWN_COMMIT);
                    return Err(
                        format!("{UNKNOWN_COMMIT}: {error}; rollback failed: {rollback}").into(),
                    );
                }
            }
            return Err(error);
        }
        if let Err(error) = tx.commit() {
            *provider_failure = Some(UNKNOWN_COMMIT);
            return Err(format!("{UNKNOWN_COMMIT}: {error}").into());
        }
        self.after_commit()
    }

    fn check_write(&self, provider_failure: Option<&'static str>) -> Result<()> {
        if let Some(failure) = self.state.lock().unwrap().failure.or(provider_failure) {
            return Err(failure.into());
        }
        if self.file != same_file::Handle::from_path(&self.database)? {
            return Err("SQLite Session database changed during write".into());
        }
        Ok(())
    }

    fn write_metadata(
        &self,
        db: &Connection,
        pending: Option<&NewHead>,
        fork: Option<&ForkLink>,
    ) -> Result<Metadata> {
        let meta = self.ensure_row(db, pending, fork)?;
        check_header(&meta, &self.header)?;
        if archive::locate(db, &self.id)?.is_some() {
            return Err("SQLite Session became cold while held for writing".into());
        }
        Ok(meta)
    }

    fn after_commit(&self) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        if let Some(failure) = state.failure {
            return Err(failure.into());
        }
        if state.pending.take().is_some() {
            self.reservation.materialized();
        }
        if !state.routed {
            if let Err(error) = self.publish() {
                state.failure = Some(PUBLICATION);
                return Err(format!("{PUBLICATION}: {error}").into());
            }
            state.routed = true;
        }
        Ok(())
    }

    fn ensure_row(
        &self,
        db: &Connection,
        pending: Option<&NewHead>,
        fork: Option<&ForkLink>,
    ) -> Result<Metadata> {
        if let Some(meta) = metadata(db, &self.id)? {
            return if pending.is_some() {
                Err(already_exists(&self.header.id).into())
            } else {
                Ok(meta)
            };
        }
        let head = pending.ok_or("SQLite Session is no longer stored")?;
        let (parent, base) = match fork {
            Some(fork) => fork.attachment(db)?,
            None => (None, 0),
        };
        db.execute(
            SqlFile::StoreInsertSegment.text()?,
            params![head.uuid, parent, base],
        )?;
        let segment = db.last_insert_rowid();
        let opened_at = if self.touch_enabled {
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64
        } else {
            0
        };
        db.execute(
            SqlFile::StoreInsertSession.text()?,
            params![
                self.id,
                serde_json::to_string(&head.header)?,
                segment,
                head.inherited,
                opened_at,
            ],
        )?;
        metadata(db, &self.id)?.ok_or("Committed Session metadata is unavailable".into())
    }

    fn insert(&self, db: &Connection, meta: &Metadata, batch: &[Encoded]) -> Result<()> {
        check_contiguous(&self.id, meta.count, batch.iter().map(|row| row.event.seq))?;
        let head = Segment::get(db, meta.head)?;
        if head.base.checked_add(head.count) != Some(meta.count) {
            return Err("SQLite Session head disagrees with its event count".into());
        }
        let mut insert = db.prepare_cached(SqlFile::StoreInsertEvent.text()?)?;
        for encoded in batch {
            let event = &encoded.event;
            insert.execute(params![
                meta.head,
                event.seq,
                event.name,
                event.time,
                event.surface,
                event.sources,
                event.ignorable,
                encoded.codec,
                encoded.contents,
            ])?;
            derived::restored(db, meta.head, event)?;
        }
        Ok(())
    }

    fn publish(&self) -> Result<()> {
        let path = self.directory.join(marker_name(&self.header.id));
        let database = WireText(crate::workspaces::path_units(&self.database)?);
        let verify = |bytes: &[u8]| -> Result<()> {
            let (id, stored) = parse_marker(std::str::from_utf8(bytes)?)?;
            if id == self.header.id && stored == database {
                Ok(())
            } else {
                Err(crate::error_classes::session_sites::changed_database().into())
            }
        };
        match fs::read(&path) {
            Ok(bytes) => verify(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                #[derive(serde::Serialize)]
                struct Marker<'a> {
                    id: &'a WireText,
                    database: &'a WireText,
                }
                let mut stage = tempfile::Builder::new()
                    .prefix(".route-")
                    .suffix(".tmp")
                    .tempfile_in(&self.directory)?;
                serde_json::to_writer(
                    stage.as_file_mut(),
                    &Marker {
                        id: &self.header.id,
                        database: &database,
                    },
                )?;
                stage.as_file_mut().write_all(b"\n")?;
                stage.as_file().sync_all()?;
                let stage = stage.into_temp_path();
                match publish_new(&stage, &path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                        verify(&fs::read(&path)?)?
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error.into()),
        }
        #[cfg(not(windows))]
        fs::File::open(&self.directory)?.sync_all()?;
        Ok(())
    }
}

impl PendingSqliteSession {
    pub(super) fn session_position(&self) -> std::result::Result<(WireText, i64), String> {
        let writer = self
            .0
            .writer
            .lock()
            .map_err(|_| "SQLite pending Session writer failed")?;
        match writer.as_ref() {
            Some(writer) => writer.session_position(),
            None => Ok((self.0.head.header.id.clone(), 0)),
        }
    }

    fn with_writer<T>(&self, action: impl FnOnce(&SqliteSessionWriter) -> Result<T>) -> Result<T> {
        let pending = &self.0;
        let mut writer = pending
            .writer
            .lock()
            .map_err(|_| "SQLite pending Session writer failed")?;
        if pending.closed.load(Ordering::Acquire) {
            return Err("Session handle is closed".into());
        }
        if writer.is_none() {
            *writer = Some(
                pending
                    .store
                    .first_writer(&pending.head, pending.reservation.clone())?,
            );
        }
        action(writer.as_ref().unwrap())
    }

    pub(super) fn release(self) -> std::result::Result<(), String> {
        let mut writer = self
            .0
            .writer
            .lock()
            .map_err(|_| "SQLite pending Session writer failed")?;
        self.0.closed.store(true, Ordering::Release);
        writer.take().map_or(Ok(()), SqliteSessionWriter::release)
    }

    pub fn append_batch(&self, batch: &[String]) -> std::result::Result<(), String> {
        if batch.is_empty() {
            return Ok(());
        }
        self.with_writer(|writer| writer.append_encoded_batch(batch))
            .map_err(super::reader_error)
    }

    pub fn flush(&self) -> std::result::Result<(), String> {
        self.with_writer(|writer| {
            if writer.core.state.lock().unwrap().routed {
                return Ok(());
            }
            writer.core.transact(None, |_, _| Ok(()))
        })
        .map_err(super::reader_error)
    }
}

impl SessionJobJournal for PendingSqliteSession {
    fn append(&self, entry: &JobJournalEntry) -> std::result::Result<(), String> {
        if entry.owner() != &self.0.head.header.id {
            return Err("Job record belongs to another Session".into());
        }
        self.with_writer(|writer| writer.append(entry).map_err(Into::into))
            .map_err(super::reader_error)
    }
}

pub(crate) fn durable_directory(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        return Ok(());
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("no Session directory parent"))?;
    durable_directory(parent)?;
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut create = fs::DirBuilder::new();
        create.mode(0o700);
        match create.create(path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => {}
            Err(error) => return Err(error),
        }
        fs::File::open(parent)?.sync_all()
    }
    #[cfg(windows)]
    {
        let staged = tempfile::Builder::new()
            .prefix(".directory-")
            .tempdir_in(parent)?;
        match publish_new(staged.path(), path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && path.is_dir() => Ok(()),
            Err(error) => Err(error),
        }
    }
}

#[cfg(not(windows))]
pub(crate) fn publish_new(staged: &Path, target: &Path) -> io::Result<()> {
    fs::hard_link(staged, target)
}

#[cfg(windows)]
pub(crate) fn publish_new(staged: &Path, target: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let parent = target
        .parent()
        .ok_or_else(|| io::Error::other("no routing directory"))?;
    let parent = fs::canonicalize(parent)?;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    };
    let staged_parent = staged
        .parent()
        .ok_or_else(|| io::Error::other("no staging directory"))?;
    let staged_parent = fs::canonicalize(staged_parent)?;
    let staged =
        wide(&staged_parent.join(staged.file_name().expect("a staged path has a filename")));
    let target = wide(&parent.join(target.file_name().expect("a marker has a filename")));
    // Both nul-terminated paths live for the call. Do not replace an existing route.
    let moved = unsafe { MoveFileExW(staged.as_ptr(), target.as_ptr(), MOVEFILE_WRITE_THROUGH) };
    if moved == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

impl SessionJobJournal for SqliteSessionWriter {
    fn append(&self, entry: &JobJournalEntry) -> std::result::Result<(), String> {
        if entry.owner() != &self.core.header.id {
            return Err("Job record belongs to another Session".into());
        }
        let json = serde_json::value::to_raw_value(entry).map_err(|error| error.to_string())?;
        let time = job_record_time()?;
        self.commits
            .submit(self.core.clone(), Batch::Journal { json, time })
            .map_err(super::reader_error)
    }
}

/// The `time` of a Session event or job record: the process clock as the
/// original's `Date.now()` (a local plugin may replace it).
pub(super) fn job_record_time() -> std::result::Result<u64, String> {
    u64::try_from(crate::plugins::now_ms()).map_err(|error| error.to_string())
}

pub(super) fn materialize_job_record(
    json: &serde_json::value::RawValue,
    seq: i64,
    time: u64,
) -> Result<String> {
    #[derive(serde::Deserialize)]
    struct Journal<'a> {
        #[serde(rename = "type")]
        name: &'a str,
        #[serde(borrow)]
        data: &'a serde_json::value::RawValue,
    }
    #[derive(serde::Serialize)]
    struct Envelope<'a> {
        #[serde(rename = "type")]
        name: &'a str,
        data: &'a serde_json::value::RawValue,
        seq: i64,
        time: u64,
    }
    let job: Journal<'_> = serde_json::from_str(json.get())?;
    Ok(serde_json::to_string(&Envelope {
        name: job.name,
        data: job.data,
        seq,
        time,
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        local_jobs::{
            Hooks, JobConfig, JobOwners, JobRequest, LiveJobOwner, LocalJobs, Outcome,
            TerminalStatus, ToolCall,
        },
        session_files::{SessionReader, SessionStore},
        session_sql::SQLITE_SESSION_FORMAT_VERSION,
    };
    use std::sync::Arc;

    fn fixture() -> (tempfile::TempDir, SqliteSessions, Header) {
        let root = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: root.path().into(),
                encoding: Encoding::Zstd,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        fs::create_dir_all(&store.directory).unwrap();
        let mut db = Connection::open(&store.database).unwrap();
        super::super::schema::upgrade(&mut db, &store.database, Encoding::Zstd).unwrap();
        let id = "writer-fixture";
        let header_text =
            format!(r#"{{"id":"{id}","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":50,"isSeeded":false}}"#);
        let header = sqlite_header(&header_text).unwrap();
        db.execute(
            SqlFile::StoreInsertSegment.text().unwrap(),
            params![
                "f175fb0f-10da-4072-a518-2784ab4a7694",
                Option::<i64>::None,
                0
            ],
        )
        .unwrap();
        db.execute(
            SqlFile::StoreInsertSession.text().unwrap(),
            params![id, header_text, db.last_insert_rowid(), 0, 0],
        )
        .unwrap();
        (root, store, header)
    }

    fn event(seq: i64) -> String {
        format!(
            r#"{{"type":"job/registered","seq":{seq},"time":50,"data":{{"jobId":"example","owner":"writer-fixture","kind":"test","label":"test","startedAt":50}}}}"#
        )
    }

    fn fork_event(seq: i64, label: &str) -> String {
        serde_json::json!({
            "type":"job/registered", "seq":seq, "time":50,
            "data":{"jobId":label,"owner":"writer-fixture","kind":"test","label":label,"startedAt":50}
        }).to_string()
    }

    fn visible_ids(db: &Connection, head: i64) -> Vec<String> {
        db.prepare(
            "SELECT json_extract(e.data, '$.jobId') FROM segment_paths p
             JOIN events e ON e.segment_id = p.member_id AND e.seq < p.end_seq
             WHERE p.segment_id = ? ORDER BY e.seq",
        )
        .unwrap()
        .query_map([head], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite fork is verified on Windows")]
    fn fork_shares_only_the_selected_prefix_and_can_attach_before_the_tail() {
        let (_root, store, parent) = fixture();
        let parent_writer = store.open_existing_writer(&parent).unwrap().unwrap();
        let prefix = [
            fork_event(0, "parent-0"),
            fork_event(1, "parent-1"),
            fork_event(2, "parent-2"),
        ];
        parent_writer.append_batch(&prefix).unwrap();

        let mut child = parent.clone();
        child.id = WireText::from("child");
        child.parent = Some(parent.id.clone());
        let failed = store.create_fork(
            &child,
            None,
            ForkSource {
                session_id: &parent.id,
                end_seq: 4,
                events: &prefix,
            },
        );
        assert!(
            matches!(failed, Err(error) if error.contains("is not persisted through 4 events"))
        );
        assert!(store.stat_sqlite(&child.id).unwrap().is_none());
        assert!(!store.directory.join(marker_name(&child.id)).exists());

        let child_events = [
            prefix[0].clone(),
            prefix[1].clone(),
            fork_event(2, "child-2"),
        ];
        let provider: &dyn SessionReader = &store;
        let child_writer = provider
            .fork_sqlite_session(
                &child,
                None,
                ForkSource {
                    session_id: &parent.id,
                    end_seq: 2,
                    events: &child_events,
                },
            )
            .unwrap()
            .unwrap();
        child_writer
            .append_batch(&[fork_event(3, "child-3")])
            .unwrap();

        let mut grandchild = child.clone();
        grandchild.id = WireText::from("grandchild");
        grandchild.parent = Some(child.id.clone());
        let grandchild_events = [prefix[0].clone(), fork_event(1, "grandchild-1")];
        let _grandchild_writer = store
            .create_fork(
                &grandchild,
                None,
                ForkSource {
                    session_id: &child.id,
                    end_seq: 1,
                    events: &grandchild_events,
                },
            )
            .unwrap();
        let db = store.open().unwrap().unwrap();
        let root = metadata(&db, "writer-fixture").unwrap().unwrap().head;
        let middle = metadata(&db, "child").unwrap().unwrap().head;
        let tip = metadata(&db, "grandchild").unwrap().unwrap().head;
        assert_eq!(Segment::get(&db, middle).unwrap().parent, Some(root));
        assert_eq!(Segment::get(&db, tip).unwrap().parent, Some(root));
        assert_eq!(visible_ids(&db, root), ["parent-0", "parent-1", "parent-2"]);
        assert_eq!(
            visible_ids(&db, middle),
            ["parent-0", "parent-1", "child-2", "child-3"]
        );
        assert_eq!(visible_ids(&db, tip), ["parent-0", "grandchild-1"]);
        assert!(store.read_history(&grandchild).is_ok());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite fork is verified on Windows")]
    fn zero_cut_fork_flushes_an_unused_parent_and_has_no_shared_segment() {
        let (_root, store, mut header) = fixture();
        header.id = WireText::from("pending-parent");
        let pending = store.create_pending(&header, None).unwrap();
        let mut child = header.clone();
        child.id = WireText::from("pending-child");
        let _child_writer = store
            .create_fork(
                &child,
                None,
                ForkSource {
                    session_id: &header.id,
                    end_seq: 0,
                    events: &[fork_event(0, "new-root")],
                },
            )
            .unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(0)
        );
        assert!(store.open_existing_writer(&header).is_err());
        let db = store.open().unwrap().unwrap();
        let child_head = metadata(&db, "pending-child").unwrap().unwrap().head;
        assert_eq!(Segment::get(&db, child_head).unwrap().parent, None);
        assert_eq!(visible_ids(&db, child_head), ["new-root"]);
        drop(pending);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite creation is verified on Windows")]
    fn abandoned_reservation_has_no_files_and_first_append_is_atomic() {
        let root = tempfile::tempdir().unwrap();
        let location = root.path().join("unused");
        let store = SqliteSessions::new(
            SessionStore {
                root: location.clone(),
                encoding: Encoding::Plain,
                cache: None,
            },
            &serde_json::json!({"coldAfterDays":0}),
        )
        .unwrap();
        let header = sqlite_header(&format!(
            r#"{{"id":"writer-fixture","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":50,"isSeeded":false}}"#
        ))
        .unwrap();

        let abandoned = store.create_pending(&header, None).unwrap();
        let before = store.stat_sqlite(&header.id).unwrap().unwrap();
        assert!(before.revision.starts_with("pending:"));
        assert_eq!(before.event_count, None);
        abandoned.append_batch(&[]).unwrap();
        assert!(!location.exists());
        assert!(store.create_pending(&header, None).is_err());
        drop(abandoned);
        assert!(store.stat_sqlite(&header.id).unwrap().is_none());
        assert!(!location.exists());

        let session = store.create_pending(&header, None).unwrap();
        let pending = store.stat_sqlite(&header.id).unwrap().unwrap();
        assert_ne!(pending.revision, before.revision);
        assert!(session
            .append_batch(&[event(1)])
            .unwrap_err()
            .contains("append seq mismatch"));
        let db = store.open().unwrap().unwrap();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM segments", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().revision,
            pending.revision
        );
        assert!(!store.directory.join(marker_name(&header.id)).exists());

        session.append_batch(&[event(0)]).unwrap();
        session.flush().unwrap();
        let stored = store.stat_sqlite(&header.id).unwrap().unwrap();
        assert_eq!(stored.event_count, Some(1));
        assert_eq!(
            stored.revision,
            format!("{}:1", pending.revision.trim_start_matches("pending:"))
        );
        assert!(store.open_existing_writer(&header).is_err());
        drop(session);
        assert!(store.open_existing_writer(&header).unwrap().is_some());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite creation is verified on Windows")]
    fn explicit_flush_materializes_an_empty_session() {
        let (root, store, mut header) = fixture();
        header.id = WireText::from("empty-new");
        let provider: &dyn SessionReader = &store;
        let pending = provider
            .create_sqlite_session(&header, None)
            .unwrap()
            .unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            None
        );
        pending.flush().unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(0)
        );
        assert!(store.directory.join(marker_name(&header.id)).is_file());
        drop(pending);
        assert!(provider.read_history(&header).is_ok());
        drop(store);
        drop(root);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite Session storage is verified on Windows")]
    fn cold_sqlite_codec_checks_deferred_declarations_before_logical_reference_shapes() {
        let (_root, store, header) = fixture();
        let writer = store.open_existing_writer(&header).unwrap().unwrap();
        writer.append_batch(&[event(0)]).unwrap();
        drop(writer);
        let db = Connection::open(&store.database).unwrap();
        // Corrupt rows the store never rewrites: lift the append-only guard first.
        db.execute_batch("DROP TRIGGER events_no_update").unwrap();
        db.execute(
            "UPDATE events SET type='request/header', data=?1, codec=?2, source_seqs=?3 WHERE seq=0",
            params![r#"{"header":{"tools":[{"deferLoading":false}]}}"#, crate::session_sql::EVENT_CODEC_JSON, r#"["bad"]"#],
        ).unwrap();
        drop(db);
        let error = store.read_history(&header).err().unwrap();
        assert!(error.contains("format v4 tool deferLoading must be true when present"), "{error}");
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite Session storage is verified on Windows")]
    fn complete_sqlite_read_finishes_codec_before_checking_message_sources() {
        let (_root, store, header) = fixture();
        let writer = store.open_existing_writer(&header).unwrap().unwrap();
        writer.append_batch(&[event(0), event(1)]).unwrap();
        drop(writer);
        let db = Connection::open(&store.database).unwrap();
        // Corrupt rows the store never rewrites: lift the append-only guard first.
        db.execute_batch("DROP TRIGGER events_no_update").unwrap();
        db.execute(
            "UPDATE events SET type='agent/inbox/spliced', data=?1, codec=?2 WHERE seq=0",
            params![r#"{"inserted":[{"source":{}}]}"#, crate::session_sql::EVENT_CODEC_JSON],
        ).unwrap();
        db.execute(
            "UPDATE events SET type='request/header', data=?1, codec=?2 WHERE seq=1",
            params![r#"{"header":{"tools":[{"deferLoading":false}]}}"#, crate::session_sql::EVENT_CODEC_JSON],
        ).unwrap();
        let error = store.read_history(&header).err().unwrap();
        assert!(error.contains("format v4 tool deferLoading must be true when present"), "{error}");
        db.execute("UPDATE events SET data=?1 WHERE seq=1", [r#"{"header":{}}"#]).unwrap();
        let error = store.read_history(&header).err().unwrap();
        assert!(error.contains("format v4 message requires a producer-owned source kind"), "{error}");
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite append is verified on Windows")]
    fn batch_failure_rolls_back_entire_suffix_and_does_not_publish_a_route() {
        let (_root, store, header) = fixture();
        let writer = store.open_existing_writer(&header).unwrap().unwrap();
        assert!(store.open_existing_writer(&header).is_err());
        assert!(writer
            .append_batch(&[event(0), event(2)])
            .unwrap_err()
            .contains("append seq mismatch"));
        writer.core.db.lock().unwrap().execute_batch(
            "CREATE TEMP TRIGGER reject_second BEFORE INSERT ON events WHEN NEW.seq=1 BEGIN SELECT RAISE(ABORT, 'fixture'); END;",
        ).unwrap();
        assert!(writer.append_batch(&[event(0), event(1)]).is_err());
        assert!(!store.directory.join(marker_name(&header.id)).exists());
        assert_eq!(
            metadata(&writer.core.db.lock().unwrap(), &writer.core.id)
                .unwrap()
                .unwrap()
                .count,
            0
        );
        writer
            .core
            .db
            .lock()
            .unwrap()
            .execute_batch("DROP TRIGGER reject_second")
            .unwrap();
        writer.append_batch(&[event(0), event(1)]).unwrap();
        drop(writer);
        assert!(store.directory.join(marker_name(&header.id)).is_file());
        assert!(store.read_history(&header).is_ok());
    }

    struct Owners(Arc<LiveJobOwner>);
    impl JobOwners for Owners {
        fn get(&self, id: &WireText) -> Option<Arc<LiveJobOwner>> {
            (self.0.id() == id).then(|| self.0.clone())
        }
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "SQLite job records are verified on Windows")]
    async fn committed_job_records_are_in_the_open_sessions_sqlite_history() {
        let (_root, store, header) = fixture();
        let journal = store.open_job_journal(&header.id).unwrap().unwrap();
        let owner = Arc::new(LiveJobOwner::new(header.id.clone(), None, Some(journal)));
        finish_job(&header, Arc::new(Owners(owner))).await;
        assert!(store.read_history(&header).is_ok());
        assert_eq!(
            job_rows(&store),
            [(0, "job/registered".into()), (1, "job/settled".into())]
        );
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "SQLite job records are verified on Windows")]
    async fn buffered_job_records_continue_after_a_durable_prefix() {
        use crate::{
            desktop_tasks::{AgentRoster, AgentView},
            live_agents::LiveAgents,
            wire_records::{
                port_index_2e0651680c30::{event_SessionEvent_5bcd9e91c867, T_SessionTitleEventData},
                port_types_3c6919c1ca5e::T_SessionTitleSource,
            },
        };

        let (_root, store, header) = fixture();
        let writer = store.open_existing_writer(&header).unwrap().unwrap();
        writer.append_batch(&[event(0)]).unwrap();
        drop(writer);
        let live = Arc::new(super::super::LiveSqliteSessions::new(Arc::new(store.clone())));
        let journal = live.open(&header).unwrap().unwrap();
        let agents = Arc::new(LiveAgents::new(Some(live.clone())));
        let view = AgentView { id: header.id.clone(), status: "running".into(), delegation_depth: header.delegation_depth, next_turn: 0, next_step: 0 };
        let agent = agents.enter(&header.id, view.clone(), None, Some(journal.clone())).unwrap();
        assert!(agents.enter(&header.id, view.clone(), None, Some(journal.clone())).is_err());
        assert_eq!(agents.list().unwrap()[0].status, "running");
        assert!(live.open(&header).is_err());
        assert!(journal.publish(vec![event(1), event(3)]).is_err());
        let input = event_SessionEvent_5bcd9e91c867(&T_SessionTitleEventData {
            f_title: "session title".into(),
            f_messageSeqs: Vec::new(),
            f_source: T_SessionTitleSource::from_user(),
        }).unwrap();
        let native = journal.append(vec![input]).unwrap();
        let record: serde_json::Value = serde_json::from_str(native[0].get()).unwrap();
        assert_eq!(record["seq"], 1);
        assert_eq!(record["data"]["title"], "session title");
        finish_job(&header, agents.clone()).await;
        live.flush().await.unwrap();
        agents.detach(&agent).await.unwrap();
        assert!(agents.list().unwrap().is_empty());
        assert!(agents.get(&header.id).is_none());
        assert_eq!(
            job_rows(&store),
            [
                (0, "job/registered".into()),
                (1, "session/title".into()),
                (2, "job/registered".into()),
                (3, "job/settled".into()),
            ]
        );
        let history = store.read_history(&header).unwrap();
        let page = serde_json::to_value(history.page(&Default::default()).unwrap()).unwrap();
        for index in [2, 3] {
            let payload = &page["records"][index]["event"]["data"];
            assert_eq!(payload["toolCall"]["callId"], "call-1");
            assert_eq!(payload["toolCall"]["rootCallId"], "root-1");
        }
        let reopened = live.open(&header).unwrap().unwrap();
        let replacement = agents.enter(&header.id, view, None, Some(reopened.clone())).unwrap();
        agents.detach(&agent).await.unwrap();
        assert_eq!(agents.list().unwrap().len(), 1);
        reopened.publish(vec![event(4)]).unwrap();
        let queued = replacement.queue_schedule_reminder(&WireText(vec![0xD800, b'!' as u16])).unwrap();
        let reminder = queued.message_id().clone();
        let acknowledged = queued.flush().await.unwrap();
        assert_eq!(acknowledged.message_id, reminder);
        assert_eq!(agents.list().unwrap()[0].next_turn, 1);
        agents.detach(&replacement).await.unwrap();
        live.close().await.unwrap();
        assert!(live.open(&header).is_err());
        assert_eq!(job_rows(&store).last().unwrap().0, 5);
        let snapshot = store.read_history(&header).unwrap();
        let queue = snapshot.inbox().unwrap().queue(crate::session_inbox::InboxTarget::NextTurn);
        assert_eq!(queue[0].id(), &reminder);
        assert!(queue[0].json().get().contains(r"\ud800"));
        assert!(store.open_existing_writer(&header).unwrap().is_some());
    }

    async fn finish_job(header: &Header, owners: Arc<dyn JobOwners>) {
        let jobs = Arc::new(LocalJobs::new(Some(owners), JobConfig::default()));
        let _controller = jobs.attach_controller(None);
        let job = jobs
            .start(
                JobRequest {
                    kind: WireText::from("demo"),
                    label: WireText::from("write history"),
                    owner: Some(header.id.clone()),
                    tool_call: Some(ToolCall {
                        call_id: "call-1".into(),
                        root_call_id: "root-1".into(),
                    }),
                    output_limit_bytes: None,
                },
                vec![],
                |_| {
                    Ok(Hooks {
                        cancel: Arc::new(|_| Ok(())),
                        done: std::future::ready(Ok(Outcome {
                            status: TerminalStatus::Completed,
                            detail: None,
                            exit_code: None,
                            result: None,
                        })),
                    })
                },
            )
            .unwrap();
        let _ = jobs
            .wait(&job, Some(&header.id), 3000.0, None)
            .await
            .unwrap();
    }

    fn job_rows(store: &SqliteSessions) -> Vec<(i64, String)> {
        let db = store.open().unwrap().unwrap();
        let mut statement = db.prepare("SELECT seq, type FROM events ORDER BY seq").unwrap();
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        rows
    }
}
