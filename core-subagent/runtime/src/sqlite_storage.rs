use crate::error_classes::{port_error_41013ff865e5 as storage_errors, NativeCause, NativeError};
use crate::wire::WireText;
use indexmap::IndexMap;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::value::RawValue;
use std::{
    collections::{HashMap, HashSet},
    fmt, fs,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard, Weak,
    },
    time::{Duration, Instant},
};

#[path = "sqlite_storage_contract.rs"]
mod contract;
use contract as sql;
pub use contract::JournalMode;

#[derive(Clone, Debug)]
pub struct StorageError {
    pub code: Option<&'static str>,
    pub message: String,
    pub causes: Vec<String>,
    native: Option<NativeError>,
}
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.native.as_ref().map(|e| e as &dyn std::error::Error)
    }
}
impl StorageError {
    pub fn native_error(&self) -> Option<&NativeError> {
        self.native.as_ref()
    }
}
impl From<rusqlite::Error> for StorageError {
    fn from(e: rusqlite::Error) -> Self {
        plain(e)
    }
}
fn plain(e: impl fmt::Display) -> StorageError {
    StorageError {
        code: None,
        message: e.to_string(),
        causes: Vec::new(),
        native: None,
    }
}
fn coded(code: &'static str, msg: impl Into<String>) -> StorageError {
    coded_with_cause(code, msg.into(), None)
}
fn coded_with_cause(
    code: &'static str,
    message: String,
    cause: Option<NativeCause>,
) -> StorageError {
    let native = storage_errors::StorageError(
        &WireText::from(code),
        &WireText::from(message.as_str()),
        cause,
    );
    StorageError {
        code: Some(code),
        message: native.message_string(),
        causes: Vec::new(),
        native: Some(native),
    }
}
type Result<T> = std::result::Result<T, StorageError>;

fn open_database(path: &Path, mode: JournalMode) -> Result<Connection> {
    let memory = path.as_os_str() == ":memory:";
    let actual = if memory {
        path.to_path_buf()
    } else {
        crate::profile_preflight::absolute(path, ".").map_err(plain)?
    };
    let conn = if memory {
        Connection::open_in_memory()?
    } else {
        let mut dirs = fs::DirBuilder::new();
        dirs.recursive(true);
        let mut file = fs::OpenOptions::new();
        file.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            dirs.mode(sql::DIR_MODE);
            file.mode(sql::FILE_MODE);
        }
        dirs.create(actual.parent().unwrap_or(&actual))
            .map_err(plain)?;
        match file.open(&actual) {
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(plain(e)),
        }
        Connection::open(&actual)?
    };
    let timeout = Duration::from_secs(5);
    conn.busy_timeout(timeout)?;
    conn.execute_batch(sql::FOREIGN_KEYS)?;
    let journal = mode.sql();
    let deadline = Instant::now() + timeout;
    loop {
        match conn.execute_batch(&journal) {
            Ok(()) => break,
            Err(e)
                if matches!(
                    e.sqlite_error_code(),
                    Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
                ) && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(20))
            }
            Err(e) => return Err(e.into()),
        }
    }
    let version: i64 = conn.query_row(sql::FORMAT, [], |row| row.get(0))?;
    if version != 0 && version != sql::VERSION {
        return Err(coded(sql::VERSION_MISMATCH, format!("storage database at \"{}\" has schema version {version}, incompatible with this build ({})", actual.display(), sql::VERSION)));
    }
    conn.execute_batch(sql::CREATE_UNITS)?;
    conn.execute_batch(sql::CREATE_GLOBALS)?;
    if version == 0 {
        conn.execute_batch(sql::STAMP_FORMAT)?;
    }
    Ok(conn)
}

struct State {
    connection: Option<Connection>,
    units: HashMap<String, Weak<UnitInner>>,
    failure: Option<StorageError>,
}
impl State {
    fn connection(&self) -> Result<&Connection> {
        let conn = self
            .connection
            .as_ref()
            .ok_or_else(|| coded(sql::CLOSED, "sqlite storage backend is closed"))?;
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        Ok(conn)
    }
    fn rollback(&mut self, unit: &str, cause: impl fmt::Display) -> Result<()> {
        let Some(conn) = &self.connection else {
            return Ok(());
        };
        if !conn.is_autocommit() {
            if let Err(e) = conn.execute_batch(sql::ROLLBACK) {
                let causes = vec![cause.to_string(), e.to_string()];
                let mut failure=coded_with_cause(sql::UNKNOWN_STATE,format!("kv unit '{unit}' write and rollback failed; the backend is unusable and must be closed and reopened"),Some(NativeCause::new(causes.clone())));
                failure.causes = causes;
                self.failure = Some(failure.clone());
                return Err(failure);
            }
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct Database(Arc<Mutex<State>>);
impl Database {
    pub fn open(path: impl AsRef<Path>, mode: JournalMode) -> Result<Self> {
        Ok(Self(Arc::new(Mutex::new(State {
            connection: Some(open_database(path.as_ref(), mode)?),
            units: HashMap::new(),
            failure: None,
        }))))
    }
    fn lock(&self) -> Result<MutexGuard<'_, State>> {
        self.0.lock().map_err(plain)
    }
    pub fn close(&self) -> Result<()> {
        let mut state = self.lock()?;
        for unit in state.units.drain().filter_map(|(_, w)| w.upgrade()) {
            unit.closed.store(true, Ordering::Relaxed);
        }
        state.connection.take();
        Ok(())
    }
    pub fn open_unit(
        &self,
        name: &str,
        version: i64,
        compatible: &[i64],
        tables: &[&str],
        global: bool,
    ) -> Result<Unit> {
        let valid = |s: &str| {
            s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        };
        let mut state = self.lock()?;
        let conn = state.connection()?;
        if !valid(name) {
            return Err(plain(format!(
                "kv unit name '{name}' violates /^[a-z][a-z0-9_]*$/"
            )));
        }
        for &table in tables {
            if !valid(table) {
                return Err(plain(format!(
                    "kv table name '{table}' in unit '{name}' violates /^[a-z][a-z0-9_]*$/"
                )));
            }
        }
        if state.units.get(name).and_then(Weak::upgrade).is_some() {
            return Err(plain(format!(
                "kv unit '{name}' is already open (double-open is a caller bug)"
            )));
        }
        let get_version = || {
            conn.query_row(sql::UNIT_VERSION, [name], |r| r.get::<_, i64>(0))
                .optional()
        };
        let stored = match get_version()? {
            Some(v) => v,
            None => match conn.execute(sql::NEW_UNIT, params![name, version]) {
                Ok(_) => version,
                Err(e)
                    if e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) =>
                {
                    get_version()?.ok_or(e)?
                }
                Err(e) => return Err(e.into()),
            },
        };
        if stored != version && !compatible.contains(&stored) {
            return Err(coded(sql::VERSION_MISMATCH,format!("kv unit '{name}' is stamped version {stored} on the medium, incompatible with descriptor version {version}")));
        }
        for &table in tables {
            conn.execute_batch(
                &sql::CREATE_TABLE.replace("{physical}", &sql::physical(name, table)),
            )?;
        }
        let mut statements = IndexMap::new();
        for &table in tables {
            let physical = sql::physical(name, table);
            let table_sql = TableSql {
                put: sql::PUT.replace("{physical}", &physical),
                remove: sql::REMOVE.replace("{physical}", &physical),
                rows: sql::ROWS.replace("{physical}", &physical),
            };
            for query in [&table_sql.put, &table_sql.remove, &table_sql.rows] {
                conn.prepare_cached(query)?;
            }
            statements.insert(table.into(), table_sql);
        }
        if global {
            conn.prepare_cached(sql::PUT_GLOBAL)?;
            conn.prepare_cached(sql::GLOBAL)?;
        }
        let inner = Arc::new(UnitInner {
            name: name.into(),
            version,
            tables: statements,
            global,
            pending_stamp: AtomicBool::new(stored != version),
            closed: AtomicBool::new(false),
        });
        state.units.insert(name.into(), Arc::downgrade(&inner));
        Ok(Unit {
            db: self.clone(),
            inner,
        })
    }
    pub(crate) fn workspace(&self) -> Result<Unit> {
        self.open_unit(
            sql::WORKSPACE,
            sql::WORKSPACE_VERSION,
            &[],
            &[sql::WORKSPACE_TABLE],
            true,
        )
    }
}

#[derive(Debug)]
struct TableSql {
    put: String,
    remove: String,
    rows: String,
}
#[derive(Debug)]
struct UnitInner {
    name: String,
    version: i64,
    tables: IndexMap<String, TableSql>,
    global: bool,
    pending_stamp: AtomicBool,
    closed: AtomicBool,
}
#[derive(Clone)]
pub struct Unit {
    db: Database,
    inner: Arc<UnitInner>,
}
impl fmt::Debug for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SqliteUnit").field(&self.inner.name).finish()
    }
}

#[derive(serde::Serialize)]
pub struct Contents {
    pub tables: IndexMap<String, IndexMap<String, Box<RawValue>>>,
    pub global: Option<Box<RawValue>>,
}
impl Unit {
    pub fn close(&self) -> Result<()> {
        let mut state = self.db.lock()?;
        if !self.inner.closed.swap(true, Ordering::Relaxed) {
            state.units.remove(&self.inner.name);
        }
        Ok(())
    }
    fn lock(&self) -> Result<MutexGuard<'_, State>> {
        let state = self.db.lock()?;
        if self.inner.closed.load(Ordering::Relaxed) {
            return Err(coded(
                sql::CLOSED,
                format!("kv unit '{}' is closed", self.inner.name),
            ));
        }
        state.connection()?;
        Ok(state)
    }
    fn table(&self, name: &str) -> Result<&TableSql> {
        self.inner.tables.get(name).ok_or_else(|| {
            plain(format!(
                "kv unit '{}' declared no table '{name}'",
                self.inner.name
            ))
        })
    }
    fn parse(&self, text: &str, slot: &str) -> Result<Box<RawValue>> {
        serde_json::from_str(text).map_err(|cause| {
            coded_with_cause(
                sql::MALFORMED_MEDIUM,
                format!(
                    "kv unit '{}' holds unparsable JSON at {slot}",
                    self.inner.name
                ),
                Some(NativeCause::from_error(cause)),
            )
        })
    }
    pub fn load_all(&self) -> Result<Contents> {
        let state = self.lock()?;
        let conn = state.connection()?;
        let mut tables = IndexMap::new();
        for (name, table) in &self.inner.tables {
            let mut stmt = conn.prepare_cached(&table.rows)?;
            let mut rows = stmt.query([])?;
            let mut records = IndexMap::new();
            while let Some(row) = rows.next()? {
                let key: String = row.get(0)?;
                let text: String = row.get(1)?;
                let value = self.parse(&text, &format!("table '{name}' key '{key}'"))?;
                records.insert(key, value);
            }
            tables.insert(name.clone(), records);
        }
        let global = if self.inner.global {
            conn.prepare_cached(sql::GLOBAL)?
                .query_row([&self.inner.name], |r| r.get::<_, String>(0))
                .optional()?
                .map(|s| self.parse(&s, "global slot"))
                .transpose()?
        } else {
            None
        };
        Ok(Contents { tables, global })
    }
    fn write(
        &self,
        state: &mut State,
        batch: bool,
        op: impl FnOnce(&Connection) -> Result<usize>,
    ) -> Result<()> {
        let conn = state.connection()?;
        let stamp = self.inner.pending_stamp.load(Ordering::Relaxed);
        if !stamp && !batch {
            op(conn)?;
            return Ok(());
        }
        conn.execute_batch(sql::BEGIN)?;
        let result = (|| -> Result<usize> {
            let changed = op(conn)?;
            if stamp && changed > 0 {
                conn.execute(
                    sql::STAMP_UNIT,
                    params![self.inner.version, self.inner.name],
                )?;
            }
            conn.execute_batch(sql::COMMIT)?;
            Ok(changed)
        })();
        match result {
            Ok(changed) => {
                if changed > 0 {
                    self.inner.pending_stamp.store(false, Ordering::Relaxed);
                }
                Ok(())
            }
            Err(e) => {
                state.rollback(&self.inner.name, &e)?;
                Err(e)
            }
        }
    }
    pub fn put_record(&self, table: &str, key: &str, value: &RawValue) -> Result<()> {
        let mut state = self.lock()?;
        let stmt = &self.table(table)?.put;
        self.write(&mut state, false, |conn| {
            Ok(conn
                .prepare_cached(stmt)?
                .execute(params![key, value.get()])?)
        })
    }
    pub(crate) fn insert_record_if_absent(
        &self,
        table: &str,
        key: &str,
        value: &RawValue,
    ) -> Result<bool> {
        let mut state = self.lock()?;
        self.table(table)?;
        let physical = sql::physical(&self.inner.name, table);
        let query = format!("INSERT INTO \"{physical}\" (key, value) VALUES (?, ?) ON CONFLICT(key) DO NOTHING");
        let mut count = 0;
        self.write(&mut state, false, |conn| {
            count = conn.prepare_cached(&query)?.execute(params![key, value.get()])?;
            Ok(count)
        })?;
        Ok(count != 0)
    }
    pub(crate) fn replace_record_if(
        &self,
        table: &str,
        key: &str,
        expected: &RawValue,
        value: &RawValue,
    ) -> Result<bool> {
        let mut state = self.lock()?;
        self.table(table)?;
        let physical = sql::physical(&self.inner.name, table);
        let query = format!("UPDATE \"{physical}\" SET value = ? WHERE key = ? AND value = ?");
        let mut changed = 0;
        self.write(&mut state, false, |conn| {
            changed = conn.prepare_cached(&query)?.execute(params![value.get(), key, expected.get()])?;
            Ok(changed)
        })?;
        Ok(changed != 0)
    }
    pub fn delete_record(&self, table: &str, key: &str) -> Result<()> {
        let mut state = self.lock()?;
        let stmt = &self.table(table)?.remove;
        self.write(&mut state, false, |conn| {
            Ok(conn.prepare_cached(stmt)?.execute([key])?)
        })
    }
    pub fn delete_records(&self, table: &str, keys: &[String]) -> Result<()> {
        let mut state = self.lock()?;
        let stmt = &self.table(table)?.remove;
        if keys.is_empty() {
            return Ok(());
        }
        self.write(&mut state, true, |conn| {
            let mut stmt = conn.prepare_cached(stmt)?;
            let mut seen = HashSet::new();
            let mut count = 0;
            for key in keys {
                if seen.insert(key) {
                    count += stmt.execute([key])?;
                }
            }
            Ok(count)
        })
    }
    pub(crate) fn delete_matching_records(
        &self,
        table: &str,
        mut matches: impl FnMut(&str, &RawValue) -> std::result::Result<bool, String>,
    ) -> Result<usize> {
        let mut state = self.lock()?;
        let statements = self.table(table)?;
        let mut count = 0;
        self.write(&mut state, true, |conn| {
            let mut select = conn.prepare_cached(&statements.rows)?;
            let mut rows = select.query([])?;
            let mut keys = Vec::new();
            while let Some(row) = rows.next()? {
                let key: String = row.get(0)?;
                let value: String = row.get(1)?;
                let value = self.parse(&value, &format!("table '{table}' key '{key}'"))?;
                if matches(&key, &value).map_err(plain)? {
                    keys.push(key);
                }
            }
            drop(rows);
            let mut remove = conn.prepare_cached(&statements.remove)?;
            for key in keys {
                count += remove.execute([key])?;
            }
            Ok(count)
        })?;
        Ok(count)
    }
    pub fn set_global(&self, value: &RawValue) -> Result<()> {
        let mut state = self.lock()?;
        if !self.inner.global {
            return Err(plain(format!(
                "kv unit '{}' declared no global slot",
                self.inner.name
            )));
        }
        self.write(&mut state, false, |conn| {
            Ok(conn
                .prepare_cached(sql::PUT_GLOBAL)?
                .execute(params![self.inner.name, value.get()])?)
        })
    }
    // Workspace commands read and mutate multiple related rows under one database transaction.
    pub(crate) fn workspace_transaction<T, E: From<String>>(
        &self,
        op: impl FnOnce(&Connection) -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        let mut state = self.lock().map_err(|e| e.to_string())?;
        let conn = state.connection().map_err(|e| e.to_string())?;
        conn.execute_batch(sql::BEGIN).map_err(|e| e.to_string())?;
        let result = op(conn).and_then(|value| {
            conn.execute_batch(sql::COMMIT).map_err(|e| e.to_string())?;
            Ok(value)
        });
        if result.is_err() {
            state
                .rollback(&self.inner.name, "workspace transaction failed")
                .map_err(|e| e.to_string())?;
        }
        result
    }
    pub(crate) fn snapshot(&self) -> Result<Snapshot<'_>> {
        let guard = self.lock()?;
        guard.connection()?.execute_batch("BEGIN")?;
        Ok(Snapshot {
            guard,
            name: &self.inner.name,
        })
    }
}
pub(crate) struct Snapshot<'a> {
    guard: MutexGuard<'a, State>,
    name: &'a str,
}
impl Snapshot<'_> {
    pub(crate) fn connection(&self) -> &Connection {
        self.guard.connection.as_ref().expect("locked open unit")
    }
}
impl Drop for Snapshot<'_> {
    fn drop(&mut self) {
        let _ = self.guard.rollback(self.name, "end read snapshot");
    }
}
pub(crate) use contract::{WORKSPACE, WORKSPACE_TABLE};
pub(crate) fn workspace_rows() -> String {
    sql::ROWS.replace("{physical}", &sql::physical(WORKSPACE, WORKSPACE_TABLE))
}
pub(crate) fn workspace_put() -> String {
    sql::PUT.replace("{physical}", &sql::physical(WORKSPACE, WORKSPACE_TABLE))
}
pub(crate) fn workspace_remove() -> String {
    sql::REMOVE.replace("{physical}", &sql::physical(WORKSPACE, WORKSPACE_TABLE))
}
pub(crate) const GLOBAL: &str = sql::GLOBAL;
pub(crate) const PUT_GLOBAL: &str = sql::PUT_GLOBAL;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journal_and_foreign_keys_belong_to_the_live_handle() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["wal", "delete", "truncate", "persist"] {
            let db =
                Database::open(dir.path().join(name), JournalMode::parse(name).unwrap()).unwrap();
            let state = db.lock().unwrap();
            let conn = state.connection().unwrap();
            assert_eq!(
                conn.query_row("PRAGMA journal_mode", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                name
            );
            assert_eq!(
                conn.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                1
            );
        }
    }
}
