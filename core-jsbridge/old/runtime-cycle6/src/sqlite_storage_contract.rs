// Generated from the pinned database, unit and workspace declarations.
#[cfg(unix)] pub(super) const DIR_MODE: u32 = 0o700;
#[cfg(unix)] pub(super) const FILE_MODE: u32 = 0o600;
pub(super) const VERSION: i64 = 1;
pub(crate) const WORKSPACE: &str = "workspace";
pub(crate) const WORKSPACE_TABLE: &str = "workspaces";
pub(crate) const WORKSPACE_VERSION: i64 = 2;
pub(super) fn physical(unit: &str, table: &str) -> String { format!("u_{unit}_{table}") }
pub(super) const VERSION_MISMATCH: &str = "version-mismatch";
pub(super) const CLOSED: &str = "closed";
pub(super) const MALFORMED_MEDIUM: &str = "malformed-medium";
pub(super) const UNKNOWN_STATE: &str = "unknown-state";
pub(super) const FOREIGN_KEYS: &str = "PRAGMA foreign_keys = ON";
pub(super) const JOURNAL: &str = "PRAGMA journal_mode = {mode}";
pub(super) const FORMAT: &str = "PRAGMA user_version";
pub(super) const CREATE_UNITS: &str = "CREATE TABLE IF NOT EXISTS units (\u{a}      name    TEXT PRIMARY KEY,\u{a}      version INTEGER NOT NULL\u{a}    ) STRICT";
pub(super) const CREATE_GLOBALS: &str = "CREATE TABLE IF NOT EXISTS unit_globals (\u{a}      unit  TEXT PRIMARY KEY REFERENCES units(name),\u{a}      value TEXT NOT NULL\u{a}    ) STRICT";
pub(super) const STAMP_FORMAT: &str = "PRAGMA user_version = 1";
pub(super) const UNIT_VERSION: &str = "SELECT version FROM units WHERE name = ?";
pub(super) const NEW_UNIT: &str = "INSERT INTO units (name, version) VALUES (?, ?)";
pub(super) const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS \"{physical}\" (\u{a}          key   TEXT PRIMARY KEY,\u{a}          value TEXT NOT NULL\u{a}        ) STRICT";
pub(super) const PUT: &str = "INSERT INTO \"{physical}\" (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value";
pub(super) const REMOVE: &str = "DELETE FROM \"{physical}\" WHERE key = ?";
pub(super) const ROWS: &str = "SELECT key, value FROM \"{physical}\"";
pub(super) const PUT_GLOBAL: &str = "INSERT INTO unit_globals (unit, value) VALUES (?, ?) ON CONFLICT(unit) DO UPDATE SET value = excluded.value";
pub(super) const GLOBAL: &str = "SELECT value FROM unit_globals WHERE unit = ?";
pub(super) const BEGIN: &str = "BEGIN IMMEDIATE";
pub(super) const STAMP_UNIT: &str = "UPDATE units SET version = ? WHERE name = ?";
pub(super) const COMMIT: &str = "COMMIT";
pub(super) const ROLLBACK: &str = "ROLLBACK";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalMode { Wal, Delete, Truncate, Persist }
impl JournalMode {
    pub fn parse(name: &str) -> Option<Self> { match name {
        "wal" => Some(Self::Wal),
        "delete" => Some(Self::Delete),
        "truncate" => Some(Self::Truncate),
        "persist" => Some(Self::Persist),
        _ => None,
    } }
    pub(super) fn sql(self) -> String { JOURNAL.replace("{mode}", match self {
        Self::Wal => "WAL",
        Self::Delete => "DELETE",
        Self::Truncate => "TRUNCATE",
        Self::Persist => "PERSIST",
    }) }
}
