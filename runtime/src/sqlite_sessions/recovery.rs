//! Database opening and preservation of unreadable SQLite stores.
use super::{derived, schema, Result, SqliteSessions};
use crate::{
    error_classes::{
        port_index_9fc3a0eae0d5::HarnessError, session_sites, NativeCause, NativeError,
    },
    session_lease::{shared_lease_root, LeaseError, SessionWriteLease},
    session_sql::BUSY_TIMEOUT_MS,
    wire::WireText,
};
use rusqlite::{Connection, OpenFlags};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

#[path = "recovery_contract.rs"]
mod port;

fn suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

impl SqliteSessions {
    pub(super) fn open(&self) -> Result<Option<Connection>> {
        self.open_db(false)
    }

    pub(super) fn open_or_create(&self) -> Result<Connection> {
        self.open_db(true)?
            .ok_or("SQLite Session database disappeared during creation".into())
    }

    pub(super) fn assert_missing_route(&self, creating: bool) -> Result<()> {
        if self.database.try_exists()? {
            return Ok(());
        }
        let markers = self.records()?;
        if markers.is_empty() || self.database.try_exists()? {
            return Ok(());
        }
        if self.report_missing {
            return Err(session_sites::orphaned_database().into());
        }
        if creating {
            eprintln!(
                "SQLite Session database \"{}\" is missing. Preserving its {} routing records.",
                self.database.display(),
                markers.len()
            );
        }
        Ok(())
    }

    fn open_db(&self, create: bool) -> Result<Option<Connection>> {
        if let Some(failure) = *self.write_failure.lock().unwrap() {
            return Err(failure.into());
        }
        let mut ready = self
            .initialized
            .lock()
            .map_err(|_| "Session provider initialization failed")?;
        let mut recovery = None;
        if !self.database.try_exists()? {
            self.assert_missing_route(false)?;
            if !create {
                return Ok(None);
            }
            recovery = Some(self.recovery_lease()?);
            self.assert_missing_route(true)?;
            {
                let _writing = self.maintenance.write();
                self.create_database_file()?;
            }
        }
        let identity = same_file::Handle::from_path(&self.database)?;
        let first = match self.connect_ready(&identity, &mut ready) {
            Ok(db) => return Ok(Some(db)),
            Err(error) => error,
        };
        self.require_unreadable(first)?;
        if recovery.is_none() {
            recovery = Some(self.recovery_lease()?);
        }

        // A cooperating process may have recovered the file between the first
        // probe and the lease. Always probe again before touching any bytes.
        let now = same_file::Handle::from_path(&self.database)?;
        if now != identity {
            return self
                .connect_ready(&now, &mut ready)
                .map(Some)
                .map_err(|error| self.open_error(error));
        }
        let damage = match self.connect_ready(&now, &mut ready) {
            Ok(db) => return Ok(Some(db)),
            Err(error) => self.require_unreadable(error)?,
        };
        drop(now);
        drop(identity);
        let _active = self.hold_session_leases()?;
        drop(ready.take());
        let _writing = self.maintenance.write();
        let preserved = self.set_aside().map_err(|error| {
            format!(
                "{}; could not preserve the unreadable Session database: {error}",
                self.damage(damage)
            )
        })?;
        self.create_database_file()?;
        drop(_writing);
        let identity = same_file::Handle::from_path(&self.database)?;
        let db = self
            .connect_ready(&identity, &mut ready)
            .map_err(|error| self.open_error(error))?;
        drop(recovery);
        eprintln!(
            "Unreadable SQLite Session records are preserved beside {}",
            preserved.display()
        );
        Ok(Some(db))
    }

    fn connect_ready(
        &self,
        identity: &same_file::Handle,
        ready: &mut Option<derived::Worker>,
    ) -> Result<Connection> {
        let connect = || -> Result<Connection> {
            let db = Connection::open_with_flags(
                &self.database,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?;
            db.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
            db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
            Ok(db)
        };
        let mut db = connect()?;
        if !ready.as_ref().is_some_and(|w| w.file == *identity) {
            let writing = self.maintenance.write();
            schema::upgrade(&mut db, &self.database, self.files.encoding)?;
            drop(writing);
            let file = same_file::Handle::from_path(&self.database)?;
            if file != *identity {
                return Err("SQLite Session database changed during open".into());
            }
            let cold = super::cold_writer::ColdMaintenance::configured(self, &file)?;
            *ready = Some(derived::Worker::start(
                file,
                connect()?,
                cold,
                self.maintenance.clone(),
            )?);
        }
        Ok(db)
    }

    fn require_unreadable(
        &self,
        error: Box<dyn std::error::Error + Send + Sync>,
    ) -> Result<rusqlite::Error> {
        match error.downcast::<rusqlite::Error>() {
            Ok(error) if port::is_unreadable(&error) && !self.report_missing => Ok(*error),
            Ok(error) => Err(self.open_error(error)),
            Err(error) => Err(error),
        }
    }

    fn open_error(
        &self,
        error: Box<dyn std::error::Error + Send + Sync>,
    ) -> Box<dyn std::error::Error + Send + Sync> {
        match error.downcast::<rusqlite::Error>() {
            Ok(error) if port::is_unreadable(&error) => self.damage(*error).into(),
            Ok(error) if port::is_busy(&error) => {
                self.locked(NativeCause::from_error(*error)).into()
            }
            Ok(error) => error,
            Err(error) => error,
        }
    }

    fn damage(&self, error: rusqlite::Error) -> NativeError {
        HarnessError(
            &WireText::from(port::unreadable_message(&self.database.to_string_lossy()).as_str()),
            &WireText::from("SESSION_STORAGE_CORRUPT"),
            Some(NativeCause::from_error(error)),
        )
    }

    fn locked(&self, cause: NativeCause) -> NativeError {
        HarnessError(
            &WireText::from(port::locked_message(&self.database.to_string_lossy()).as_str()),
            &WireText::from("SESSION_STORAGE_LOCKED"),
            Some(cause),
        )
    }

    fn recovery_lease(&self) -> Result<SessionWriteLease> {
        super::write::durable_directory(&self.directory)?;
        self.acquire_recovery_lock(&self.directory.join(".recovery-lock"))
    }

    fn acquire_recovery_lock(&self, lock: &Path) -> Result<SessionWriteLease> {
        match SessionWriteLease::acquire(lock, &WireText::from("SQLite recovery")) {
            Ok(lease) => Ok(lease),
            Err(error @ LeaseError::Owned(_)) => {
                Err(self.locked(NativeCause::from_error(error)).into())
            }
            Err(error) => Err(error.into()),
        }
    }

    fn hold_session_leases(&self) -> Result<Vec<SessionWriteLease>> {
        let root = shared_lease_root(&self.database)?;
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut leases = Vec::new();
        for entry in entries {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                leases.push(self.acquire_recovery_lock(&entry.path())?);
            }
        }
        Ok(leases)
    }

    fn create_database_file(&self) -> Result<()> {
        match crate::atomic_write::exclusive(&self.database, 0o600) {
            Ok(file) => {
                file.sync_all()?;
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    fn set_aside(&self) -> Result<PathBuf> {
        let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S-%3fZ");
        let stamp = format!(".unreadable-{timestamp}-{}", uuid::Uuid::new_v4().simple());
        let aside = suffix(&self.database, &stamp);
        let mut plan = vec![
            (suffix(&self.database, "-wal"), suffix(&aside, "-wal")),
            (suffix(&self.database, "-shm"), suffix(&aside, "-shm")),
            (suffix(&self.database, ".cold"), suffix(&aside, ".cold")),
        ];
        for marker in self.records()? {
            let path = self.directory.join(marker);
            plan.push((path.clone(), suffix(&path, &stamp)));
        }
        // Until every companion is preserved the original database path stays
        // present. On failure, restore every completed move before returning.
        plan.push((self.database.clone(), aside.clone()));
        relocate(&plan)?;
        #[cfg(not(windows))]
        fs::File::open(&self.directory)?.sync_all()?;
        Ok(aside)
    }
}

fn relocate(plan: &[(PathBuf, PathBuf)]) -> Result<()> {
    let mut moved = Vec::new();
    for (source, target) in plan {
        match move_new(source, target) {
            Ok(()) => moved.push((source, target)),
            Err(error)
                if error.kind() == io::ErrorKind::NotFound
                    && !source.try_exists().unwrap_or(true) => {}
            Err(error) => {
                let failures = moved
                    .into_iter()
                    .rev()
                    .filter_map(|(from, to)| {
                        move_new(to, from)
                            .err()
                            .map(|failure| format!("{}: {failure}", to.display()))
                    })
                    .collect::<Vec<_>>();
                if failures.is_empty() {
                    return Err(error.into());
                }
                return Err(format!(
                    "{error}; could not restore preserved files: {}",
                    failures.join(", ")
                )
                .into());
            }
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    if to.try_exists()? {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "recovery destination exists",
        ));
    }
    fs::rename(from, to)
}

#[cfg(windows)]
fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    super::write::publish_new(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session_files::{sqlite_header, Encoding, SessionReader, SessionStore},
        session_sql::SQLITE_SESSION_FORMAT_VERSION,
    };

    fn fixture(mode: &str) -> (tempfile::TempDir, SqliteSessions) {
        let temp = tempfile::tempdir().unwrap();
        let store = SqliteSessions::new(
            SessionStore {
                root: temp.path().into(),
                encoding: Encoding::Plain,
                cache: None,
            },
            &serde_json::json!({"recovery":mode, "coldAfterDays":0}),
        )
        .unwrap();
        fs::create_dir_all(&store.directory).unwrap();
        (temp, store)
    }

    fn route(store: &SqliteSessions, id: &WireText) -> PathBuf {
        let path = store.directory.join(super::super::marker_name(id));
        fs::write(
            &path,
            serde_json::to_vec(&serde_json::json!({
                "id": id,
                "database": WireText(crate::workspaces::path_units(&store.database).unwrap()),
            }))
            .unwrap(),
        )
        .unwrap();
        path
    }

    fn preserved_files(store: &SqliteSessions) -> Vec<PathBuf> {
        fs::read_dir(&store.directory)
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .contains(".unreadable-")
            })
            .collect()
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn report_leaves_an_unreadable_database_and_its_records_in_place() {
        let (_temp, store) = fixture("report");
        let marker = route(&store, &WireText::from("historical"));
        let bytes = b"invalid SQLite contents, retained for repair";
        fs::write(&store.database, bytes).unwrap();
        assert!(store.headers().unwrap_err().contains("unreadable"));
        assert_eq!(fs::read(&store.database).unwrap(), bytes);
        assert!(marker.is_file());
        assert!(preserved_files(&store).is_empty());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn replace_keeps_the_unreadable_bytes_and_moves_the_old_route_out_of_listing() {
        let (_temp, store) = fixture("replace");
        let marker = route(&store, &WireText::from("historical"));
        let route_bytes = fs::read(&marker).unwrap();
        let bytes = b"invalid SQLite contents, retained in backup";
        fs::write(&store.database, bytes).unwrap();
        assert!(store.headers().unwrap().is_empty());
        assert!(store.database.is_file());
        assert!(!marker.exists());
        let backups = preserved_files(&store);
        let contents = backups
            .iter()
            .filter(|path| path.is_file())
            .map(|path| fs::read(path).unwrap())
            .collect::<Vec<_>>();
        assert!(contents.iter().any(|content| content == bytes));
        assert!(contents.contains(&route_bytes));
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn active_session_lease_prevents_replacement_of_unreadable_bytes() {
        let (_temp, store) = fixture("replace");
        let bytes = b"invalid SQLite contents, while a writer still holds a lease";
        fs::write(&store.database, bytes).unwrap();
        let lock = shared_lease_root(&store.database)
            .unwrap()
            .join("active-session");
        let guard = SessionWriteLease::acquire(&lock, &WireText::from("active-session")).unwrap();
        assert!(store
            .headers()
            .unwrap_err()
            .contains("locked by another process"));
        assert_eq!(fs::read(&store.database).unwrap(), bytes);
        assert!(preserved_files(&store).is_empty());
        drop(guard);
        assert!(store.headers().unwrap().is_empty());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn newer_schema_is_refused_without_replacing_the_database() {
        use crate::session_sql::{APPLICATION_ID, SCHEMA_VERSION};
        let (_temp, store) = fixture("replace");
        let db = Connection::open(&store.database).unwrap();
        db.pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        db.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(db);
        assert!(store.headers().unwrap_err().contains("newer than version"));
        assert!(preserved_files(&store).is_empty());
        let db = Connection::open(&store.database).unwrap();
        let version = db
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION + 1);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn missing_database_replacement_keeps_old_routes_for_operator_restore() {
        let (_temp, store) = fixture("replace");
        let marker = route(&store, &WireText::from("historical"));
        let route_bytes = fs::read(&marker).unwrap();
        let header = sqlite_header(&format!(
            r#"{{"id":"new-session","version":{SQLITE_SESSION_FORMAT_VERSION},"createdAt":10,"isSeeded":false}}"#
        ))
        .unwrap();
        let writer = store.create_pending(&header, None).unwrap();
        assert!(!store.database.exists());
        writer.flush().unwrap();
        assert_eq!(
            store.stat_sqlite(&header.id).unwrap().unwrap().event_count,
            Some(0)
        );
        assert_eq!(fs::read(&marker).unwrap(), route_bytes);
        assert!(store.header_for_id(&WireText::from("historical")).is_err());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "SQLite recovery is verified on Windows")]
    fn failed_move_restores_already_moved_companion_files() {
        let (_temp, store) = fixture("replace");
        let first = store.directory.join("one");
        let second = store.directory.join("two");
        let moved = store.directory.join("moved");
        let occupied = store.directory.join("existing");
        fs::write(&first, b"first").unwrap();
        fs::write(&second, b"second").unwrap();
        fs::write(&occupied, b"preserve").unwrap();
        assert!(relocate(&[
            (first.clone(), moved.clone()),
            (second.clone(), occupied.clone())
        ])
        .is_err());
        assert_eq!(fs::read(first).unwrap(), b"first");
        assert_eq!(fs::read(second).unwrap(), b"second");
        assert_eq!(fs::read(occupied).unwrap(), b"preserve");
        assert!(!moved.exists());
    }
}
