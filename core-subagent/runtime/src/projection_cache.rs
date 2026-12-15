use crate::native_json_schema::Schema;
use crate::wire::{WireMap, WireText};
use indexmap::IndexMap;
use rusqlite::{Connection, OpenFlags};
use serde_json::value::{to_raw_value, RawValue};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

#[path = "projection_cache_contract.rs"]
mod contract;
#[path = "projection_view_contract.rs"]
mod definitions;
pub use contract::DOMAIN;
#[path = "projection_fold.rs"]
mod fold;
#[path = "projection_native.rs"]
pub mod native;

// The spine's subagent identity projection, for tests only: `plugins/subagent`
// is not in the shared plugin tree yet, so no Host mounts its unit.
#[cfg(test)]
#[allow(dead_code)]
#[path = "plugins/subagent/descriptor.rs"]
mod descriptor;
#[cfg(test)]
#[allow(dead_code)]
#[path = "plugins/subagent/projection.rs"]
pub(crate) mod spine_subagent_projection;
pub use fold::{ProjectionBaseline, ProjectionCursor, ProjectionRegistry};
pub(crate) use fold::advance_model_selection;

type Raw = Box<RawValue>;
type Object = WireMap<Raw>;
fn property<'a>(object: &'a Object, name: &str) -> Option<&'a Raw> {
    object.get(&name.encode_utf16().collect::<Vec<_>>())
}

enum View {
    Identity,
    Record(&'static [(&'static str, &'static str, Option<&'static str>)]),
}
impl View {
    fn apply(&self, state: Raw) -> Option<Raw> {
        match self {
            Self::Identity => Some(state),
            Self::Record(fields) => {
                let object: Object = serde_json::from_str(state.get()).ok()?;
                let mut result = IndexMap::new();
                for &(key, member, fallback) in *fields {
                    let mut value = property(&object, member);
                    if let Some(other) = fallback {
                        if value.is_none_or(|v| v.get() == "null") {
                            value = property(&object, other);
                        }
                    }
                    if let Some(value) = value {
                        result.insert(key, value);
                    }
                }
                to_raw_value(&result).ok()
            }
        }
    }
}
pub(crate) struct Projection {
    pub(crate) key: &'static str,
    owner: &'static str,
    pub(crate) version: u64,
    summary: bool,
    init: fn(&fold::Input) -> Result<fold::Js, String>,
    apply: fn(&fold::Js, &fold::Input) -> Result<fold::Js, String>,
    state: Schema,
    view: View,
    wire: Schema,
}
impl Projection {
    pub(crate) fn read(&self, raw: &RawValue) -> Option<Raw> {
        let state = self.state.parse(raw)?;
        self.publish(state)
    }
    fn publish(&self, state: Raw) -> Option<Raw> {
        let output = self.view.apply(state)?;
        self.wire.parse(output.as_ref())
    }
}

#[derive(Clone)]
pub enum DomainStorage {
    Json(PathBuf),
    Sqlite(PathBuf),
    MountedSqlite(crate::sqlite_storage::Unit),
}
#[derive(Clone)]
pub struct ProjectionCache {
    backend: DomainStorage,
    units: Vec<CacheUnit>,
}

/// One summary unit as the checkpoint reader sees it: its key, its state
/// version (a persisted row of another version is skipped), and its reader.
#[derive(Clone)]
pub(crate) struct CacheUnit {
    pub(crate) key: &'static str,
    pub(crate) version: u64,
    unit: fold::Unit,
}
impl CacheUnit {
    pub(crate) fn read(&self, raw: &RawValue) -> Option<Raw> {
        match &self.unit {
            fold::Unit::Generated(unit) => unit.read(raw),
            fold::Unit::Native(unit) => unit.read(raw),
        }
    }
}
impl ProjectionCache {
    pub fn configured(backend: DomainStorage, enabled: impl FnMut(&str) -> bool) -> Self {
        Self::from_registry(backend, ProjectionRegistry::configured(enabled))
    }
    pub(crate) fn from_registry(backend: DomainStorage, registry: ProjectionRegistry) -> Self {
        let units = registry
            .units
            .into_iter()
            .filter(|unit| unit.summary())
            .map(|unit| CacheUnit { key: unit.key(), version: unit.version(), unit })
            .collect();
        Self { backend, units }
    }
    pub(crate) fn reader(&self) -> Option<Reader<'_>> {
        let backend = match &self.backend {
            DomainStorage::Json(dir) => Medium::Json(dir),
            DomainStorage::MountedSqlite(unit) => Medium::MountedSqlite(unit.snapshot().ok()?),
            DomainStorage::Sqlite(path) => {
                let connection =
                    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
                connection.execute_batch("BEGIN").ok()?;
                let format: i64 = connection
                    .query_row("PRAGMA user_version", [], |r| r.get(0))
                    .ok()?;
                let version: u64 = connection
                    .query_row("SELECT version FROM units WHERE name = ?1", [DOMAIN], |r| {
                        r.get(0)
                    })
                    .ok()?;
                if (format != 0 && format != contract::SQLITE_FORMAT)
                    || !contract::VERSIONS.contains(&version)
                {
                    return None;
                }
                Medium::Sqlite(connection)
            }
        };
        Some(Reader {
            backend,
            units: &self.units,
        })
    }
}
pub(crate) fn open_sqlite_unit(
    db: &crate::sqlite_storage::Database,
) -> Result<crate::sqlite_storage::Unit, crate::sqlite_storage::StorageError> {
    let (version, compatible) = contract::VERSIONS
        .split_first()
        .expect("projection descriptor version");
    let compatible: Vec<i64> = compatible.iter().map(|&n| n as i64).collect();
    db.open_unit(
        DOMAIN,
        *version as i64,
        &compatible,
        &[contract::TABLE],
        false,
    )
}
fn read_sqlite_record(connection: &Connection, id: &str) -> Option<HashMap<String, Raw>> {
    let value: String = connection
        .query_row(contract::SELECT_RECORD, [id], |r| r.get(0))
        .ok()?;
    serde_json::from_str(&value).ok()
}
enum Medium<'a> {
    Json(&'a Path),
    Sqlite(Connection),
    MountedSqlite(crate::sqlite_storage::Snapshot<'a>),
}
pub(crate) struct Reader<'a> {
    backend: Medium<'a>,
    pub(crate) units: &'a [CacheUnit],
}
impl Reader<'_> {
    pub(crate) fn record(&self, id: &WireText) -> Option<HashMap<String, Raw>> {
        let id = String::from_utf16(&id.0).ok()?;
        match &self.backend {
            Medium::Json(dir) => {
                if id.is_empty()
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                {
                    return None;
                }
                let bytes = fs::read(
                    dir.join(DOMAIN)
                        .join(contract::TABLE)
                        .join(format!("{id}.json")),
                )
                .ok()?;
                #[derive(serde::Deserialize)]
                struct Document {
                    version: f64,
                    record: HashMap<String, Raw>,
                }
                let doc: Document = serde_json::from_slice(&bytes).ok()?;
                contract::VERSIONS
                    .contains(&crate::session_files::format_count(doc.version)?)
                    .then_some(doc.record)
            }
            Medium::Sqlite(connection) => read_sqlite_record(connection, &id),
            Medium::MountedSqlite(snapshot) => read_sqlite_record(snapshot.connection(), &id),
        }
    }
}
