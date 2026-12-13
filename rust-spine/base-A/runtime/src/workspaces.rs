use crate::{js_text, remote_failure::RemoteFailure, wire::WireText};
type BusinessResult<T> = std::result::Result<T, RemoteFailure>;
use chrono::{SecondsFormat, Utc};
use indexmap::{IndexMap, IndexSet};
mod feed;
use crate::sqlite_storage::{self, Database, JournalMode, Unit};
pub use feed::WorkspaceFeed;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

type Result<T> = std::result::Result<T, String>;
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    path: Box<RawValue>,
    title: Box<RawValue>,
    session_ids: Vec<WireText>,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mutation {
    operation: String,
    workspace_id: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Order {
    initialized: bool,
    workspace_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_mutation: Option<Mutation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default_workspace_id: Option<String>,
    #[serde(default)]
    archived_session_ids: Vec<WireText>,
    #[serde(default)]
    pinned_session_ids: Vec<WireText>,
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub workspace_id: String,
    pub path: Vec<u16>,
    pub title: Vec<u16>,
    pub session_ids: Vec<WireText>,
    pub created_at: String,
    pub updated_at: String,
}

impl Record {
    fn view(&self, id: &str) -> Result<View> {
        Ok(View {
            workspace_id: id.to_owned(),
            path: js_text::from_json(&self.path)?,
            title: js_text::from_json(&self.title)?,
            session_ids: self.session_ids.clone(),
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
        })
    }
}

#[derive(Serialize)]
pub struct Created {
    pub workspace: View,
    pub created: bool,
}

#[cfg(windows)]
pub fn path_units(path: &Path) -> Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    Ok(path.as_os_str().encode_wide().collect())
}
#[cfg(not(windows))]
pub fn path_units(path: &Path) -> Result<Vec<u16>> {
    Ok(path
        .to_str()
        .ok_or("Path is not representable as text")?
        .encode_utf16()
        .collect())
}
#[cfg(windows)]
pub(crate) fn input_path(units: &[u16]) -> Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    Ok(std::ffi::OsString::from_wide(units).into())
}
#[cfg(not(windows))]
pub(crate) fn input_path(units: &[u16]) -> Result<PathBuf> {
    Ok(String::from_utf16(units).map_err(error)?.into())
}

fn canonical_dir(units: &[u16]) -> Result<PathBuf> {
    let path = input_path(units)?;
    if !path.is_absolute() {
        return Err(format!(
            "Workspace path is not fully qualified: '{}'",
            path.display()
        ));
    }
    let canonical = dunce::canonicalize(&path).map_err(error)?;
    if !fs::metadata(&canonical).map_err(error)?.is_dir() {
        return Err(format!(
            "cannot create a workspace at '{}': path is not a directory",
            canonical.display()
        ));
    }
    Ok(canonical)
}

fn initial_title(path: &Path) -> Result<Vec<u16>> {
    if let Some(name) = path.file_name() {
        return path_units(Path::new(name));
    }
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if let Some(Component::Prefix(prefix)) = path.components().next() {
            if let Prefix::UNC(_, share) | Prefix::VerbatimUNC(_, share) = prefix.kind() {
                return path_units(Path::new(share));
            }
        }
    }
    path_units(path)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct UnitStamp {
    name: String,
    version: u64,
}
#[derive(serde::Deserialize)]
struct WorkspaceDocument {
    unit: UnitStamp,
    global: Option<Order>,
    tables: IndexMap<String, Box<RawValue>>,
}
#[derive(serde::Serialize)]
struct OutputDocument<'a> {
    unit: UnitStamp,
    global: &'a Order,
    tables: IndexMap<&'static str, &'a IndexMap<String, Record>>,
}

struct Registry {
    order: Order,
    records: IndexMap<String, Record>,
    changed: IndexSet<String>,
    order_changed: bool,
}
impl Registry {
    fn from_parts(order: Order, records: IndexMap<String, Record>) -> Result<Self> {
        let mut registry = Self {
            order,
            records,
            changed: IndexSet::new(),
            order_changed: false,
        };
        if let Some(mutation) = registry.order.pending_mutation.take() {
            if !matches!(mutation.operation.as_str(), "create" | "delete")
                || registry
                    .order
                    .workspace_ids
                    .contains(&mutation.workspace_id)
            {
                return Err("Inconsistent workspace mutation marker".into());
            }
            registry.remove_record(&mutation.workspace_id);
            registry.order_changed = true;
        }
        let ids: HashSet<_> = registry.order.workspace_ids.iter().collect();
        if ids.len() != registry.order.workspace_ids.len()
            || ids.iter().any(|id| !registry.records.contains_key(*id))
            || (registry.order.initialized && ids.len() != registry.records.len())
        {
            return Err("Workspace records and registry order disagree".into());
        }
        let mut paths = HashSet::new();
        let mut sessions = HashSet::new();
        for row in registry.records.values() {
            if !paths.insert(js_text::from_json(&row.path)?) {
                return Err("Duplicate workspace path".into());
            }
            for id in &row.session_ids {
                if !sessions.insert(&id.0) {
                    return Err("Session accounted to multiple workspace records".into());
                }
            }
        }
        Ok(registry)
    }
    fn from_sql(tx: &Connection) -> Result<Self> {
        let stored: Option<String> = tx
            .query_row(sqlite_storage::GLOBAL, [sqlite_storage::WORKSPACE], |r| {
                r.get(0)
            })
            .optional()
            .map_err(error)?;
        let order = stored
            .map(|s| serde_json::from_str(&s))
            .transpose()
            .map_err(error)?
            .unwrap_or_default();
        let mut records = IndexMap::new();
        let mut query = tx
            .prepare_cached(&sqlite_storage::workspace_rows())
            .map_err(error)?;
        let iter = query
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(error)?;
        for row in iter {
            let (id, data) = row.map_err(error)?;
            records.insert(id, serde_json::from_str(&data).map_err(error)?);
        }
        Self::from_parts(order, records)
    }
    fn from_json(file: &Path) -> Result<Self> {
        let data = match fs::read(file) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Self::from_parts(Order::default(), IndexMap::new())
            }
            Err(e) => return Err(error(e)),
        };
        let mut doc: WorkspaceDocument = serde_json::from_slice(&data).map_err(error)?;
        if doc.unit.name != "workspace" || doc.unit.version != 2 {
            return Err("Unsupported workspace JSON unit".into());
        }
        Self::from_parts(
            doc.global.unwrap_or_default(),
            doc.tables
                .shift_remove("workspaces")
                .map(|value| serde_json::from_str(value.get()))
                .transpose()
                .map_err(error)?
                .unwrap_or_default(),
        )
    }
    fn remove_record(&mut self, id: &str) {
        self.records.shift_remove(id);
        self.changed.insert(id.to_string());
    }
    fn save_record(&mut self, id: &str, record: &Record) -> Result<()> {
        self.records.insert(id.into(), record.clone());
        self.changed.insert(id.into());
        Ok(())
    }
    fn save_order(&mut self) -> Result<()> {
        self.order_changed = true;
        Ok(())
    }
    fn flush_sql(&self, tx: &Connection) -> Result<()> {
        if self.order_changed {
            tx.execute(
                sqlite_storage::PUT_GLOBAL,
                params![
                    sqlite_storage::WORKSPACE,
                    serde_json::to_string(&self.order).map_err(error)?
                ],
            )
            .map_err(error)?;
        }
        for id in &self.changed {
            if let Some(record) = self.records.get(id) {
                tx.execute(
                    &sqlite_storage::workspace_put(),
                    params![id, serde_json::to_string(record).map_err(error)?],
                )
                .map_err(error)?;
            } else {
                tx.execute(&sqlite_storage::workspace_remove(), [id])
                    .map_err(error)?;
            }
        }
        Ok(())
    }
    fn flush_json(&self, file: &Path) -> Result<()> {
        if !self.order_changed && self.changed.is_empty() {
            return Ok(());
        }
        let doc = OutputDocument {
            unit: UnitStamp {
                name: "workspace".into(),
                version: 2,
            },
            global: &self.order,
            tables: IndexMap::from([("workspaces", &self.records)]),
        };
        let mut tmp = tempfile::NamedTempFile::new_in(
            file.parent()
                .ok_or_else(|| "Missing workspace parent".to_string())?,
        )
        .map_err(error)?;
        serde_json::to_writer_pretty(&mut tmp, &doc).map_err(error)?;
        tmp.write_all(b"\n")
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(error)?;
        tmp.persist(file).map_err(error)?;
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum WorkspaceFile {
    Json(PathBuf),
    Sqlite(PathBuf),
    MountedSqlite(Unit),
    Observed(std::sync::Arc<WorkspaceFeed>),
}

fn with_registry<T, E: From<String>>(
    file: &WorkspaceFile,
    op: impl FnOnce(&mut Registry) -> std::result::Result<T, E>,
) -> std::result::Result<T, E> {
    let (file, mut followers) = match file {
        WorkspaceFile::Observed(feed) => (&feed.file, Some(feed.lock()?)),
        file => (file, None),
    };
    let mut frames = Vec::new();
    let apply = |r: &mut Registry| {
        let before = followers
            .as_ref()
            .filter(|s| !s.is_empty())
            .map(|_| r.order.clone());
        let result = op(r)?;
        if let Some(before) = before {
            frames = feed::increments(&before, r)?;
        }
        Ok::<_, E>(result)
    };
    let result = match file {
        WorkspaceFile::Observed(_) => unreachable!("workspace feed wraps a storage backend"),
        WorkspaceFile::Json(file) => {
            let mut dirs = fs::DirBuilder::new();
            dirs.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                dirs.mode(0o700);
            }
            dirs.create(
                file.parent()
                    .ok_or_else(|| "Missing workspace parent".to_string())?,
            )
            .map_err(error)?;
            let lock = fs::File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(file.with_extension("native.lock"))
                .map_err(error)?;
            lock.lock().map_err(error)?;
            let mut registry = Registry::from_json(file)?;
            let value = apply(&mut registry)?;
            registry.flush_json(file)?;
            value
        }
        WorkspaceFile::Sqlite(_) | WorkspaceFile::MountedSqlite(_) => {
            let unit = match file {
                WorkspaceFile::Sqlite(path) => Database::open(path, JournalMode::Wal)
                    .and_then(|db| db.workspace())
                    .map_err(error)?,
                WorkspaceFile::MountedSqlite(unit) => unit.clone(),
                _ => unreachable!(),
            };
            unit.workspace_transaction(|conn| {
                let mut registry = Registry::from_sql(conn)?;
                let value = apply(&mut registry)?;
                registry.flush_sql(conn)?;
                Ok::<_, E>(value)
            })?
        }
    };
    if let Some(followers) = followers.as_mut() {
        for frame in frames {
            followers.retain(|_, send| send(&frame));
        }
    }
    Ok(result)
}

pub fn migrate_port_workspace(legacy: &Path, file: &WorkspaceFile) -> Result<()> {
    let WorkspaceFile::Json(target) = file else {
        return Ok(());
    };
    if legacy == target
        || target.try_exists().map_err(error)?
        || !legacy.try_exists().map_err(error)?
    {
        return Ok(());
    }
    with_registry(file, |dest| {
        if target.try_exists().map_err(error)? {
            return Ok(());
        }
        with_registry(&WorkspaceFile::Sqlite(legacy.into()), |src| {
            dest.order = src.order.clone();
            dest.records = src.records.clone();
            dest.save_order()
        })
    })
}

// Bootstrap is a one-time registry operation. A later unregister must not
// re-create a workspace merely because its history is still in storage.
pub fn initialize_from_history(
    file: &WorkspaceFile,
    headers: &[crate::session_files::Header],
) -> Result<()> {
    with_registry(file, |r| {
        if r.order.initialized {
            return Ok(());
        }
        let mut groups: IndexMap<Vec<u16>, Vec<&crate::session_files::Header>> = IndexMap::new();
        for header in headers {
            let Some(cwd) = header.cwd.as_ref() else {
                continue;
            };
            let Ok(path) = canonical_dir(&cwd.0) else {
                continue;
            };
            groups.entry(path_units(&path)?).or_default().push(header);
        }
        let mut by_path = HashMap::new();
        let mut owners = HashMap::new();
        for (id, rec) in &r.records {
            by_path.insert(js_text::from_json(&rec.path)?, id.clone());
            for s in &rec.session_ids {
                owners.insert(s.0.clone(), id.clone());
            }
        }
        let mut times = HashMap::new();
        for (path, mut group) in groups {
            group.sort_by(|a, b| {
                b.created_at
                    .cmp(&a.created_at)
                    .then_with(|| a.id.0.cmp(&b.id.0))
            });
            let time = group[0].created_at;
            let id = by_path
                .get(&path)
                .cloned()
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let mut ids: Vec<_> = group
                .into_iter()
                .filter(|h| owners.get(&h.id.0).is_none_or(|owner| owner == &id))
                .map(|h| h.id.clone())
                .collect();
            if let Some(previous) = r.records.get(&id) {
                let historical: HashSet<_> = ids.iter().map(|s| s.0.clone()).collect();
                ids.extend(
                    previous
                        .session_ids
                        .iter()
                        .filter(|s| !historical.contains(&s.0))
                        .cloned(),
                );
                if ids != previous.session_ids {
                    let mut updated = previous.clone();
                    updated.session_ids = ids;
                    updated.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
                    r.save_record(&id, &updated)?;
                }
            } else if !ids.is_empty() {
                let at = chrono::DateTime::<Utc>::from_timestamp_millis(time as i64)
                    .ok_or("invalid session creation date")?
                    .to_rfc3339_opts(SecondsFormat::Millis, true);
                let record = Record {
                    path: js_text::to_json(&path).map_err(error)?,
                    title: js_text::to_json(&initial_title(&input_path(&path)?)?).map_err(error)?,
                    session_ids: ids,
                    created_at: at.clone(),
                    updated_at: at,
                };
                r.save_record(&id, &record)?;
            }
            times.insert(id, time as i64);
        }
        let ranks: HashMap<_, _> = r
            .order
            .workspace_ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.clone(), i))
            .collect();
        let mut ids: Vec<_> = r.records.keys().cloned().collect();
        for (id, rec) in &r.records {
            if !times.contains_key(id) {
                let date = chrono::DateTime::parse_from_rfc3339(&rec.created_at).map_err(error)?;
                times.insert(id.clone(), date.timestamp_millis());
            }
        }
        ids.sort_by(|a, b| {
            times[b]
                .cmp(&times[a])
                .then_with(|| {
                    ranks
                        .get(a)
                        .unwrap_or(&usize::MAX)
                        .cmp(ranks.get(b).unwrap_or(&usize::MAX))
                })
                .then_with(|| a.cmp(b))
        });
        r.order.workspace_ids = ids;
        r.order.initialized = true;
        r.save_order()
    })
}

// The registry keeps durable candidates. A missing absolute directory keeps its
// owner, while a moved, invalid, or absent header drops out of the projection.
struct CandidatePaths<'a> {
    sessions: HashMap<&'a [u16], &'a [u16]>,
    directories: HashMap<&'a [u16], Option<Vec<u16>>>,
}
impl<'a> CandidatePaths<'a> {
    fn new(headers: &'a [crate::session_files::Header]) -> Result<Self> {
        let mut sessions = HashMap::new();
        let mut directories = HashMap::new();
        for header in headers {
            let Some(cwd) = &header.cwd else { continue };
            let key = cwd.0.as_slice();
            sessions.insert(header.id.0.as_slice(), key);
            if directories.contains_key(key) {
                continue;
            }
            let Ok(path) = input_path(key) else { continue };
            if path.is_absolute() {
                match dunce::canonicalize(path) {
                    Ok(full) if full.is_dir() => {
                        directories.insert(key, Some(path_units(&full)?));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        directories.insert(key, None);
                    }
                    _ => {}
                }
            }
        }
        Ok(Self {
            sessions,
            directories,
        })
    }
    fn projected_ids(&self, record: &Record) -> Result<Vec<WireText>> {
        let path = js_text::from_json(&record.path)?;
        Ok(record
            .session_ids
            .iter()
            .filter(|id| {
                self.sessions
                    .get(id.0.as_slice())
                    .and_then(|dir| self.directories.get(dir))
                    .is_some_and(|resolved| resolved.as_ref().is_none_or(|p| p == &path))
            })
            .cloned()
            .collect())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountMembers {
    workspace_id: String,
    session_ids: Vec<WireText>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OrderSummary {
    id: WireText,
    updated_at: f64,
    blank: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent_id: Option<WireText>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRows {
    items: Vec<crate::session_files::Summary>,
    workspaces: Vec<AccountMembers>,
    order_summaries: Vec<OrderSummary>,
    pinned_session_ids: Vec<WireText>,
    archived_session_ids: Vec<WireText>,
}
pub fn read_session_history(
    file: &WorkspaceFile,
    workspace: &str,
    sessions: &dyn crate::session_files::SessionReader,
    id: &WireText,
) -> Result<crate::session_history::Snapshot> {
    observe_session_history(file, workspace, sessions, id).map(|(_, snapshot)| snapshot)
}
pub fn observe_session_history(
    file: &WorkspaceFile,
    workspace: &str,
    sessions: &dyn crate::session_files::SessionReader,
    id: &WireText,
) -> Result<(
    crate::session_files::Header,
    crate::session_history::Snapshot,
)> {
    let headers = sessions.headers()?;
    let paths = CandidatePaths::new(&headers)?;
    with_registry(file, |r| -> Result<()> {
        let record = r.records.get(workspace).ok_or("Workspace not found")?;
        if r.order.archived_session_ids.contains(id) {
            return Err("Archived sessions cannot be opened".into());
        }
        if !paths.projected_ids(record)?.contains(id) {
            return Err("Session not found in workspace".into());
        }
        Ok(())
    })?;
    let header = headers
        .into_iter()
        .find(|h| h.id == *id && h.origin.is_none())
        .ok_or("Session not found in workspace")?;
    let snapshot = sessions.read_history(&header)?;
    Ok((header, snapshot))
}
pub fn list_sessions(
    file: &WorkspaceFile,
    workspace: &str,
    sessions: &dyn crate::session_files::SessionReader,
) -> Result<SessionRows> {
    let headers = sessions.headers()?;
    let paths = CandidatePaths::new(&headers)?;
    let (workspaces, pinned_session_ids, archived_session_ids) =
        with_registry(file, |r| -> Result<_> {
            if !r.records.contains_key(workspace) {
                return Err("Workspace not found".into());
            }
            let accounts = r
                .order
                .workspace_ids
                .iter()
                .map(|id| {
                    Ok(AccountMembers {
                        workspace_id: id.clone(),
                        session_ids: paths.projected_ids(&r.records[id])?,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            Ok((
                accounts,
                r.order.pinned_session_ids.clone(),
                r.order.archived_session_ids.clone(),
            ))
        })?;
    let selected = workspaces
        .iter()
        .find(|w| w.workspace_id == workspace)
        .ok_or("Workspace not found")?;
    let members: HashSet<_> = selected
        .session_ids
        .iter()
        .map(|id| id.0.as_slice())
        .collect();
    let mut items = Vec::new();
    let mut order_summaries = Vec::new();
    for row in sessions.summarize(headers) {
        order_summaries.push(OrderSummary {
            id: row.session_id.clone(),
            updated_at: row.updated_at,
            origin: row.origin.clone(),
            parent_id: row.parent_session_id.clone(),
            blank: row.blank,
        });
        if members.contains(row.session_id.0.as_slice()) {
            items.push(row);
        }
    }
    Ok(SessionRows {
        items,
        workspaces,
        order_summaries,
        pinned_session_ids,
        archived_session_ids,
    })
}

pub(crate) fn set_session_pin(
    file: &WorkspaceFile,
    id: WireText,
    pinned: bool,
    session_known: impl FnOnce(&WireText) -> Result<bool>,
) -> BusinessResult<Vec<WireText>> {
    with_registry(file, |registry| {
        if registry.order.pinned_session_ids.contains(&id) != pinned {
            if pinned {
                if registry.order.archived_session_ids.contains(&id) {
                    return Err(RemoteFailure::archived_pin(&id));
                }
                if !session_known(&id)? {
                    return Err(RemoteFailure::unknown_pin(&id));
                }
                registry.order.pinned_session_ids.insert(0, id);
            } else {
                registry.order.pinned_session_ids.retain(|old| *old != id);
            }
            registry.save_order()?;
        }
        Ok(registry.order.pinned_session_ids.clone())
    })
}

pub(crate) fn unarchive_session(
    file: &WorkspaceFile,
    id: &WireText,
) -> BusinessResult<Vec<WireText>> {
    with_registry(file, |registry| {
        if registry.order.archived_session_ids.contains(id) {
            registry.order.archived_session_ids.retain(|old| old != id);
            registry.save_order()?;
        }
        Ok(registry.order.archived_session_ids.clone())
    })
}

pub(crate) fn insert_session_before(
    file: &WorkspaceFile,
    store: &dyn crate::session_files::SessionReader,
    key: &WireText,
    session: &WireText,
    before: Option<&WireText>,
) -> BusinessResult<View> {
    with_registry(file, |registry| {
        let id =
            String::from_utf16(&key.0).map_err(|_| RemoteFailure::workspace_not_found(&key.0))?;
        let record = registry
            .records
            .get(&id)
            .ok_or_else(|| RemoteFailure::workspace_not_found(&key.0))?;
        let missing_source = !record.session_ids.contains(session);
        if missing_source || before.is_some_and(|anchor| !record.session_ids.contains(anchor)) {
            return Err(RemoteFailure::invalid_session_move(
                key,
                &js_text::from_json(&record.path)?,
                session,
                before,
                missing_source,
            ));
        }
        let mut updated = record.clone();
        if before != Some(session) {
            updated.session_ids.retain(|id| id != session);
            let at = before
                .and_then(|anchor| updated.session_ids.iter().position(|id| id == anchor))
                .unwrap_or(updated.session_ids.len());
            updated.session_ids.insert(at, session.clone());
        }
        let headers = store.headers()?;
        updated.session_ids = CandidatePaths::new(&headers)?.projected_ids(&updated)?;
        if record.session_ids != updated.session_ids {
            updated.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
            registry.save_record(&id, &updated)?;
        }
        Ok(updated.view(&id)?)
    })
}

pub fn list(file: &WorkspaceFile) -> Result<Vec<View>> {
    with_registry(file, |r| {
        r.order
            .workspace_ids
            .iter()
            .map(|id| r.records[id].view(id))
            .collect()
    })
}

pub fn session_is_archived(file: &WorkspaceFile, session: &WireText) -> Result<bool> {
    with_registry(file, |registry| Ok(registry.order.archived_session_ids.contains(session)))
}

pub(crate) fn attach_session_at(
    file: &WorkspaceFile,
    directory: &WireText,
    header_cwd: Option<&WireText>,
    session: &WireText,
) -> Result<()> {
    let directory = path_units(&canonical_dir(&directory.0)?)?;
    with_registry(file, |registry| {
        let mut found = None;
        for (id, record) in &registry.records {
            if js_text::from_json(&record.path)? == directory {
                found = Some((id.clone(), record.clone()));
                break;
            }
        }
        let Some((id, mut record)) = found else {
            return Ok(());
        };
        if record.session_ids.contains(session) {
            return Ok(());
        }
        let cwd = header_cwd.ok_or("The Session header has no working directory")?;
        if path_units(&canonical_dir(&cwd.0)?)? != directory {
            return Err("The Session header working directory differs from the Workspace".into());
        }
        record.session_ids.insert(0, session.clone());
        record.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        registry.save_record(&id, &record)
    })
}

pub(crate) fn attach_created_session(file: &WorkspaceFile, id: &str, header: &crate::session_files::Header) -> Result<()> {
    with_registry(file, |registry| {
        let mut record = registry.records.get(id).cloned().ok_or("Workspace no longer exists")?;
        if record.session_ids.contains(&header.id) {
            return Ok(());
        }
        let cwd = header.cwd.as_ref().ok_or("The Session header has no working directory")?;
        if path_units(&canonical_dir(&cwd.0)?)? != js_text::from_json(&record.path)? {
            return Err("The Session header working directory differs from the Workspace".into());
        }
        record.session_ids.insert(0, header.id.clone());
        record.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        registry.save_record(id, &record)
    })
}

pub(crate) fn fork_workspace(
    file: &WorkspaceFile,
    source: &crate::session_files::Header,
    store: &dyn crate::session_files::SessionReader,
) -> Result<Option<String>> {
    let mut lineage = vec![source.clone()];
    let mut visited = HashSet::from([source.id.clone()]);
    let mut parent = source.parent.clone();
    while let Some(id) = parent {
        if !visited.insert(id.clone()) {
            break;
        }
        let Some((header, _)) = store.workspace_file_session(&id, false)? else {
            break;
        };
        parent = header.parent.clone();
        lineage.push(header);
    }
    let candidates = CandidatePaths::new(&lineage)?;
    with_registry(file, |registry| {
        let mut projections = Vec::new();
        for id in &registry.order.workspace_ids {
            projections.push((id, candidates.projected_ids(&registry.records[id])?));
        }
        Ok(lineage.iter().find_map(|header| {
            projections.iter().find(|(_, members)| members.contains(&header.id))
                .map(|(workspace, _)| (*workspace).clone())
        }))
    })
}

pub(crate) fn attach_forked_session(
    file: &WorkspaceFile,
    workspace: &str,
    child: &crate::session_files::Header,
) -> Result<()> {
    with_registry(file, |registry| {
        let mut record = registry.records.get(workspace).cloned().ok_or("Workspace not found")?;
        if record.session_ids.contains(&child.id) {
            return Ok(());
        }
        let cwd = child.cwd.as_ref().ok_or("The Session header has no working directory")?;
        if path_units(&canonical_dir(&cwd.0)?)? != js_text::from_json(&record.path)? {
            return Err("The Session header working directory differs from the Workspace".into());
        }
        record.session_ids.insert(0, child.id.clone());
        record.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        registry.save_record(workspace, &record)
    })
}

fn create_canonical(
    r: &mut Registry,
    canonical: &Path,
    title_path: &Path,
    first_use: bool,
) -> Result<Created> {
    let path = path_units(canonical)?;
    for (id, record) in &r.records {
        if js_text::from_json(&record.path)? == path {
            return Ok(Created {
                workspace: record.view(id)?,
                created: false,
            });
        }
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let record = Record {
        path: js_text::to_json(&path).map_err(error)?,
        title: js_text::to_json(&initial_title(title_path)?).map_err(error)?,
        session_ids: Vec::new(),
        created_at: now.clone(),
        updated_at: now,
    };
    r.save_record(&id, &record)?;
    r.order.workspace_ids.insert(0, id.clone());
    r.order.initialized = true;
    if first_use {
        r.order.default_workspace_id = Some(id.clone());
    }
    r.save_order()?;
    Ok(Created {
        workspace: record.view(&id)?,
        created: true,
    })
}

pub fn create(file: &WorkspaceFile, input: &[u16]) -> Result<Created> {
    let canonical = canonical_dir(input)?;
    with_registry(file, |r| create_canonical(r, &canonical, &canonical, false))
}

pub(crate) fn initialize_default(
    file: &WorkspaceFile,
    has_session_service: Result<bool>,
    mut has_sessions: impl FnMut() -> Result<bool>,
    resolve_directory: impl FnOnce() -> Result<PathBuf>,
) -> Result<Option<View>> {
    with_registry(file, |r| {
        if let Some(id) = &r.order.default_workspace_id {
            return r.records.get(id).map(|row| row.view(id)).transpose();
        }
        if !has_session_service? {
            return Err("default Workspace initialization requires the Session store".into());
        }
        if !r.order.workspace_ids.is_empty()
            || !r.order.archived_session_ids.is_empty()
            || has_sessions()?
        {
            return Ok(None);
        }
        let requested = resolve_directory()?;
        if !requested.is_absolute() {
            return Err(format!(
                "Workspace path is not fully qualified: '{}'",
                requested.display()
            ));
        }
        fs::create_dir_all(&requested).map_err(error)?;
        let canonical = dunce::canonicalize(&requested).map_err(error)?;
        // A Session may arrive while the account's Documents folder is being prepared.
        if has_sessions()? {
            return Ok(None);
        }
        Ok(Some(
            create_canonical(r, &canonical, &requested, true)?.workspace,
        ))
    })
}

pub fn rename(file: &WorkspaceFile, id: &str, input: &[u16]) -> BusinessResult<View> {
    rename_by_units(file, &WireText::from(id), input)
}

pub(crate) fn rename_by_units(
    file: &WorkspaceFile,
    key: &WireText,
    input: &[u16],
) -> BusinessResult<View> {
    let title = js_text::trim(input);
    if title.is_empty() {
        return Err(RemoteFailure::bad_request(
            "Workspace rename requires a non-blank title",
        ));
    }
    with_registry(file, |r| {
        let id =
            String::from_utf16(&key.0).map_err(|_| RemoteFailure::workspace_not_found(&key.0))?;
        let id = id.as_str();
        let record = r
            .records
            .get(id)
            .ok_or_else(|| RemoteFailure::workspace_not_found(&key.0))?;
        if js_text::from_json(&record.title)? == title {
            return Ok(record.view(id)?);
        }
        for (other, entry) in &r.records {
            if other != id && js_text::from_json(&entry.title)? == title {
                return Err(RemoteFailure::name_conflict(title));
            }
        }
        let mut record = record.clone();
        record.title = js_text::to_json(title).map_err(error)?;
        record.updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        r.save_record(id, &record)?;
        Ok(record.view(id)?)
    })
}

pub fn unregister(file: &WorkspaceFile, id: &str) -> BusinessResult<()> {
    with_registry(file, |r| {
        if !r.records.contains_key(id) {
            return Err(RemoteFailure::workspace_not_found(&WireText::from(id).0));
        }
        r.remove_record(id);
        r.order.workspace_ids.retain(|key| key != id);
        r.order.initialized = true;
        Ok(r.save_order()?)
    })
}

pub fn insert_before(
    file: &WorkspaceFile,
    id: &str,
    before: Option<&str>,
) -> BusinessResult<Vec<String>> {
    order_by_units(
        file,
        &WireText::from(id),
        before.map(WireText::from).as_ref(),
    )
}

pub(crate) fn order_by_units(
    file: &WorkspaceFile,
    key: &WireText,
    anchor: Option<&WireText>,
) -> BusinessResult<Vec<String>> {
    with_registry(file, |r| {
        let lookup = |value: &WireText| {
            String::from_utf16(&value.0)
                .ok()
                .filter(|id| r.records.contains_key(id))
                .ok_or_else(|| RemoteFailure::workspace_not_found(&value.0))
        };
        let moved = lookup(key)?;
        let id = moved.as_str();
        let target = anchor.map(lookup).transpose()?;
        let before = target.as_deref();
        if before != Some(id) {
            let mut order = r.order.workspace_ids.clone();
            order.retain(|key| key != id);
            let at = before
                .and_then(|key| order.iter().position(|value| value == key))
                .unwrap_or(order.len());
            order.insert(at, id.to_owned());
            if order != r.order.workspace_ids {
                r.order.workspace_ids = order;
                r.save_order()?;
            }
        }
        Ok(r.order.workspace_ids.clone())
    })
}
