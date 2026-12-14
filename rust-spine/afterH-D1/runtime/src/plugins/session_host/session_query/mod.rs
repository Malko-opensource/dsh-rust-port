//! The SQLite full-text session search engine (`@deepseek-ai/dsh-session-query-sqlite`
//! `SqliteSessionQueryEngine.searchSessions`, original 841f76d).
//!
//! A disposable FTS5 (`unicode61`) index: persisted Sessions in
//! `persisted_sessions`/`persisted_docs`, live Sessions in connection-local
//! `temp.live_sessions`/`temp.live_docs`. Every search first reconciles the
//! index with the store and the bound live writers, then ranks one best event
//! per Session by match count, document length, recency and id.
//!
//! Design note (original → Rust): the original's persistence `revision` is
//! the store's stat-derived file revision; the Rust `SessionReader` has none,
//! so a persisted Session's revision is the digest of its stored log (the same
//! change detection, paid for by reading each cold log per search).
pub mod documents;
pub mod observe;

use super::search::{Cancel, EventFilter, QueryError, SearchPage, SearchRequest, SessionFilter, SessionHit, EventHit, SessionSearchProvider};
use crate::{
    session_files::{Header, SessionReader},
    session_history::Snapshot,
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
};
use base64::Engine as _;
use documents::{Document, FTS_HIGHLIGHT_END, FTS_HIGHLIGHT_START};
use rusqlite::{params_from_iter, types::Value as Sql, Connection};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

/// The bound live writers as observed on the host thread (thread policy
/// layer A), for a search whose reconciliation runs on the blocking pool: the
/// engine then reads no live writer itself. Each bound Session's header and
/// documents, read under its writer's lock; its ids shadow the stored logs.
pub struct LiveView {
    ids: HashSet<String>,
    sessions: Vec<(Header, Result<Observed, QueryError>)>,
    /// Each observed Session's log length: the cut this view searched.
    cut: HashMap<String, usize>,
}

impl LiveView {
    /// The ids of the live owners this view shadows the store with.
    pub fn ids(&self) -> &HashSet<String> {
        &self.ids
    }

    /// The ids of the writers bound now (the membership a view taken now would hold).
    pub fn bound_ids(live: &LiveSqliteSessions) -> HashSet<String> {
        crate::debug_assert_host_thread!();
        live.bound_ids().iter().map(text_of).collect()
    }

    /// Whether every Session of this view still has the log length it was
    /// searched at (no live append since).
    pub fn same_cut(&self, live: &LiveSqliteSessions) -> bool {
        crate::debug_assert_host_thread!();
        self.cut.iter().all(|(id, count)| {
            let key = WireText::from(id.as_str());
            live.bound(&key)
                .and_then(|writer| live.observe_bound(&writer, |snapshot| snapshot.event_count()).ok())
                == Some(*count)
        })
    }

    /// No live writers.
    pub fn empty() -> Self {
        Self { ids: HashSet::new(), sessions: Vec::new(), cut: HashMap::new() }
    }

    /// Observe every bound writer of `live` now.
    pub fn observe(live: &LiveSqliteSessions) -> Self {
        crate::debug_assert_host_thread!();
        let sessions: Vec<_> = live
            .bound_headers()
            .into_iter()
            .filter_map(|header| {
                let writer = live.bound(&header.id)?;
                let (observed, count) =
                    live.observe_bound(&writer, |snapshot| (observe(&header, snapshot), snapshot.event_count())).ok()?;
                Some((header, observed, count))
            })
            .collect();
        let cut = sessions.iter().map(|(header, _, count)| (text_of(&header.id), *count)).collect();
        let sessions: Vec<_> = sessions.into_iter().map(|(header, observed, _)| (header, observed)).collect();
        // A writer released while it was being read is not live any more.
        let ids = sessions.iter().map(|(header, _)| text_of(&header.id)).collect();
        Self { ids, sessions, cut }
    }
}

/// [`LiveView`] carried by a [`SearchRequest`]: `None` reads the engine's own
/// live writers (a caller already on the host thread).
#[derive(Clone, Default)]
pub struct LiveInput(pub Option<Arc<LiveView>>);

impl std::fmt::Debug for LiveInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "LiveInput(view)" } else { "LiveInput(engine)" })
    }
}

impl PartialEq for LiveInput {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

pub const SCHEMA_VERSION: i64 = 8;
pub const APPLICATION_ID: i64 = 0x44534851;
pub const DEFAULT_LIMIT: u64 = 20;
pub const MAX_LIMIT: u64 = 100;
pub const SNIPPET_CHARS: u64 = 240;
const SQLITE_MAX_PAGE_LIMIT: u64 = 9_007_199_254_740_991 - 1;
const PORTABLE_VARIABLE_LIMIT: usize = 32_766;
const FTS5_OUTER_PREDICATE_LIMIT: usize = 14;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

const INVALID_FILTER: &str = "SESSION_QUERY_INVALID_FILTER";
const INDEX_FAILED: &str = "SESSION_QUERY_INDEX_FAILED";

/// `openAt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenAt {
    Startup,
    FirstSearch,
    Never,
}

/// The resolved `@deepseek-ai/dsh-session-query-sqlite` config.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub path: String,
    pub open_at: OpenAt,
    pub journal_mode: String,
    pub default_limit: u64,
    pub max_limit: u64,
    pub snippet_chars: u64,
}

fn invalid_config(detail: &str) -> QueryError {
    QueryError::new("SESSION_QUERY_INVALID_CONFIG", format!("session-search SQLite config: {detail}"))
}

impl Config {
    /// `resolveConfig`: defaults and validation of the plugin config object.
    pub fn resolve(raw: &serde_json::Map<String, serde_json::Value>) -> Result<Self, QueryError> {
        let path = raw.get("path").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        if path.trim().is_empty() {
            return Err(invalid_config("path must not be blank"));
        }
        let open_at = match raw.get("openAt").map(|v| v.as_str()) {
            None | Some(Some("startup")) => OpenAt::Startup,
            Some(Some("first-search")) => OpenAt::FirstSearch,
            Some(Some("never")) => OpenAt::Never,
            _ => return Err(invalid_config("openAt is not supported")),
        };
        let page = |name: &str, default: u64| -> Result<u64, QueryError> {
            match raw.get(name) {
                None => Ok(default),
                Some(v) => v
                    .as_f64()
                    .filter(|n| n.fract() == 0.0 && *n >= 1.0 && *n <= SQLITE_MAX_PAGE_LIMIT as f64)
                    .map(|n| n as u64)
                    .ok_or_else(|| invalid_config(&format!("{name} must be an integer between 1 and {SQLITE_MAX_PAGE_LIMIT}"))),
            }
        };
        let default_limit = page("defaultLimit", DEFAULT_LIMIT)?;
        let max_limit = page("maxLimit", MAX_LIMIT)?;
        let snippet_chars = match raw.get("snippetChars") {
            None => SNIPPET_CHARS,
            Some(v) => v
                .as_f64()
                .filter(|n| n.fract() == 0.0 && *n >= 1.0)
                .map(|n| n as u64)
                .ok_or_else(|| invalid_config("snippetChars must be a positive integer"))?,
        };
        if default_limit > max_limit {
            return Err(invalid_config("defaultLimit must be less than or equal to maxLimit"));
        }
        let journal_mode = match raw.get("journalMode") {
            None => "wal".to_string(),
            Some(v) => match v.as_str() {
                Some(mode @ ("wal" | "delete" | "truncate" | "persist")) => mode.to_string(),
                _ => return Err(invalid_config("journalMode is not supported")),
            },
        };
        Ok(Self { path, open_at, journal_mode, default_limit, max_limit, snippet_chars })
    }
}

/// One observed Session: header columns, digest, and semantic documents.
#[derive(Clone)]
struct Observed {
    header: Header,
    inherited: u64,
    documents: Vec<Document>,
    fingerprint: String,
}

fn digest(header: &Header, inherited: u64, events: &[&serde_json::value::RawValue]) -> String {
    let mut hash = Sha256::new();
    hash.update(serde_json::to_string(header).unwrap_or_default().as_bytes());
    hash.update(inherited.to_string().as_bytes());
    for event in events {
        hash.update(b"\n");
        hash.update(event.get().as_bytes());
    }
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(hash.finalize())
}

fn observe(header: &Header, snapshot: &Snapshot) -> Result<Observed, QueryError> {
    let events: Vec<_> = snapshot.event_wires().collect();
    let documents = documents::build(events.iter().copied())
        .map_err(|e| QueryError::new("SESSION_QUERY_INVALID_SURFACE", e))?;
    let inherited = snapshot.inherited_count() as u64;
    Ok(Observed {
        fingerprint: digest(header, inherited, &events),
        header: header.clone(),
        inherited,
        documents,
    })
}

struct Ready {
    db: Connection,
    global_generation: i64,
    local_generation: i64,
}

/// `SqliteSessionQueryEngine` restricted to `searchSessions`.
pub struct SqliteSearch {
    config: Config,
    store: Arc<dyn SessionReader>,
    live: Option<Arc<LiveSqliteSessions>>,
    instance: String,
    /// The index, shared with [`SqliteSearch::detached`] handles.
    state: Arc<Mutex<Option<Result<Ready, String>>>>,
}

fn text_of(id: &WireText) -> String {
    String::from_utf16_lossy(&id.0)
}

/// `assertNotAborted`.
fn aborted(cancel: &Cancel) -> Result<(), QueryError> {
    if cancel.is_cancelled() {
        return Err(QueryError::new("SESSION_QUERY_ABORTED", "session-search aborted"));
    }
    Ok(())
}

/// `sameHeader` (persistence listing comparison).
fn same_header(a: &Header, b: &Header) -> bool {
    a.id == b.id
        && a.created_at == b.created_at
        && a.cwd == b.cwd
        && a.parent == b.parent
        && a.seeded == b.seeded
        && a.delegation_depth == b.delegation_depth
        && a.agent_preset == b.agent_preset
}

/// `samePersistenceSnapshots`: the same ids, revisions and headers.
fn same_listing(before: &[(Header, Option<String>)], after: &[(Header, Option<String>)]) -> bool {
    before.len() == after.len()
        && before.iter().all(|(header, revision)| {
            after
                .iter()
                .any(|(other, other_revision)| other.id == header.id && other_revision == revision && same_header(header, other))
        })
}

/// `assertSessionHeadersCompatible`.
fn compatible(a: &Header, b: &Header) -> Result<(), QueryError> {
    if a.id != b.id
        || a.created_at != b.created_at
        || a.cwd != b.cwd
        || a.parent != b.parent
        || a.seeded != b.seeded
        || a.delegation_depth != b.delegation_depth
    {
        return Err(QueryError::new(
            "SESSION_QUERY_SOURCE_CONFLICT",
            format!("session source headers conflict for session \"{}\"", text_of(&a.id)),
        ));
    }
    Ok(())
}

impl SqliteSearch {
    /// Mount the engine; `openAt: "startup"` opens the index now.
    pub fn new(config: Config, store: Arc<dyn SessionReader>, live: Option<Arc<LiveSqliteSessions>>) -> Result<Self, QueryError> {
        let engine = Self {
            config,
            store,
            live,
            instance: uuid::Uuid::new_v4().to_string(),
            state: Arc::new(Mutex::new(None)),
        };
        if engine.config.open_at == OpenAt::Startup {
            let mut state = engine.state.lock().unwrap();
            let opened = open_database(&engine.config.path, &engine.config.journal_mode);
            if let Err(error) = &opened {
                return Err(QueryError::new(INDEX_FAILED, format!("session-search SQLite index failed to open: {error}")));
            }
            *state = Some(opened);
        }
        Ok(engine)
    }

    fn search(&self, request: &SearchRequest) -> Result<SearchPage, QueryError> {
        // An engine that holds the live writer registry is host state: only
        // the host thread may run it ([`SessionSearchProvider::detached`] is
        // the handle for a blocking job).
        if self.live.is_some() {
            crate::debug_assert_host_thread!();
        }
        if self.config.open_at == OpenAt::Never {
            return Err(QueryError::new(
                "SESSION_QUERY_SEARCH_DISABLED",
                "session search is disabled: this deployment configures the session-query index with openAt \"never\"",
            ));
        }
        let normalized = normalize_request(request, &self.config)?;
        let cancel = &request.cancel;
        aborted(cancel)?;
        let mut state = self.state.lock().unwrap();
        let ready = match state.get_or_insert_with(|| open_database(&self.config.path, &self.config.journal_mode)) {
            Ok(ready) => ready,
            Err(error) => {
                return Err(QueryError::new(INDEX_FAILED, format!("session-search SQLite index failed to open: {error}")))
            }
        };
        self.reconcile(ready, request.live.0.as_deref(), cancel)?;
        aborted(cancel)?;
        let generation = ready.global_generation.to_string();
        let fingerprint = fingerprint(&normalized);
        let offset = match &normalized.cursor {
            None => 0,
            Some(cursor) => decode_cursor(cursor, &self.instance, &fingerprint, &generation)?,
        };
        let rows = query_sessions(&ready.db, &normalized, offset)?;
        let has_more = rows.len() as u64 > normalized.limit;
        let snippet_chars = self.config.snippet_chars as usize;
        let items = rows
            .into_iter()
            .take(normalized.limit as usize)
            .map(|row| SessionHit {
                session_id: row.session_id.clone(),
                live: row.live,
                persisted: row.persisted,
                best_match: EventHit {
                    session_id: row.session_id,
                    seq: row.seq,
                    event_type: row.event_type,
                    time: row.time,
                    surface: row.surface,
                    snippet: documents::snippet(&row.marked_text, snippet_chars),
                },
            })
            .collect();
        let next_cursor = has_more.then(|| encode_cursor(&self.instance, &fingerprint, &generation, offset + normalized.limit));
        Ok(SearchPage { items, next_cursor })
    }

    /// `_observeStable`: persisted Sessions not shadowed by a live owner, and
    /// every live owner. The durable listing (with its persistence revisions)
    /// is taken before and after the cold reads and must agree, and a live
    /// owner's header must be compatible with its durable one.
    #[allow(clippy::type_complexity)]
    fn observe_stable(
        &self,
        indexed: &HashMap<String, String>,
        view: Option<&LiveView>,
        cancel: &Cancel,
    ) -> Result<(HashMap<String, (Header, String, Option<Observed>)>, HashMap<String, Observed>), QueryError> {
        let persistence_failed = |e: String| {
            QueryError::new(
                "SESSION_QUERY_PERSISTENCE_FAILED",
                format!("session-search persistence observation failed: {e}"),
            )
        };
        let bound = |id: &WireText| match view {
            Some(view) => view.ids.contains(&text_of(id)),
            None => self.live.as_ref().is_some_and(|live| live.bound(id).is_some()),
        };
        for _attempt in 0..2 {
            aborted(cancel)?;
            let initially_live: HashSet<String> = match view {
                Some(view) => view.ids.clone(),
                None => self.live.as_ref().map(|l| l.bound_ids().iter().map(text_of).collect()).unwrap_or_default(),
            };
            let before = self.store.revisions().map_err(persistence_failed)?;
            let mut persisted = HashMap::new();
            for (header, revision) in &before {
                let id = text_of(&header.id);
                if let Some(revision) = revision.as_ref().filter(|revision| indexed.get(&id) == Some(*revision)) {
                    persisted.insert(id, (header.clone(), revision.clone(), None));
                    continue;
                }
                aborted(cancel)?;
                if initially_live.contains(&id) || bound(&header.id) {
                    // Shadowed by a live owner: nothing is read.
                    let revision = revision.clone().or_else(|| indexed.get(&id).cloned()).unwrap_or_default();
                    persisted.insert(id, (header.clone(), revision, None));
                    continue;
                }
                let snapshot = super::cold_snapshot(self.store.as_ref(), header).map_err(persistence_failed)?;
                let observed = observe(header, &snapshot)?;
                // A backend without revisions is compared by content.
                let revision = revision.clone().unwrap_or_else(|| observed.fingerprint.clone());
                let loaded = (indexed.get(&id) != Some(&revision)).then_some(observed);
                persisted.insert(id, (header.clone(), revision, loaded));
            }
            aborted(cancel)?;
            let after = self.store.revisions().map_err(persistence_failed)?;
            if !same_listing(&before, &after) {
                continue;
            }
            let mut live = HashMap::new();
            if let Some(view) = view {
                for (header, observed) in &view.sessions {
                    let key = text_of(&header.id);
                    if let Some((durable, _, _)) = persisted.get(&key) {
                        compatible(header, durable)?;
                    }
                    live.insert(key, observed.clone()?);
                }
            } else if let Some(sessions) = &self.live {
                let headers = sessions.bound_headers();
                for header in headers {
                    let Some(writer) = sessions.bound(&header.id) else { continue };
                    let key = text_of(&header.id);
                    if let Some((durable, _, _)) = persisted.get(&key) {
                        compatible(&header, durable)?;
                    }
                    if let Ok(observed) = sessions.observe_bound(&writer, |snapshot| observe(&header, snapshot)) {
                        live.insert(key, observed?);
                    }
                }
            }
            let now_live: HashSet<String> = live.keys().cloned().collect();
            if now_live != initially_live {
                continue;
            }
            return Ok((persisted, live));
        }
        Err(QueryError::new(
            "SESSION_QUERY_PERSISTENCE_FAILED",
            "session-search persistence observation did not stabilize after one retry",
        ))
    }

    /// `_reconcile`.
    fn reconcile(&self, ready: &mut Ready, view: Option<&LiveView>, cancel: &Cancel) -> Result<(), QueryError> {
        let sql_failed = |e: rusqlite::Error| QueryError::new(INDEX_FAILED, format!("session-search reconciliation failed: {e}"));
        let indexed_persisted: HashMap<String, String> = {
            let mut statement = ready.db.prepare("SELECT id, revision FROM persisted_sessions").map_err(sql_failed)?;
            let rows = statement
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
                .map_err(sql_failed)?;
            rows.collect::<Result<_, _>>().map_err(sql_failed)?
        };
        let indexed_live: HashMap<String, (String, i64)> = {
            let mut statement = ready.db.prepare("SELECT id, fingerprint, persisted FROM temp.live_sessions").map_err(sql_failed)?;
            let rows = statement
                .query_map([], |row| Ok((row.get::<_, String>(0)?, (row.get::<_, String>(1)?, row.get::<_, i64>(2)?))))
                .map_err(sql_failed)?;
            rows.collect::<Result<_, _>>().map_err(sql_failed)?
        };
        let (persisted, live) = self.observe_stable(&indexed_persisted, view, cancel)?;
        let mut persistent_changes: Vec<(&String, &Observed)> = persisted
            .iter()
            .filter_map(|(_, (_, revision, loaded))| loaded.as_ref().map(|loaded| (revision, loaded)))
            .collect();
        persistent_changes.sort_by(|a, b| a.1.header.id.0.cmp(&b.1.header.id.0));
        let persistent_deletes: Vec<&String> = indexed_persisted.keys().filter(|id| !persisted.contains_key(*id)).collect();
        let mut live_changes: Vec<(&String, &Observed)> = live
            .iter()
            .filter(|(id, entry)| {
                let flag = i64::from(persisted.contains_key(*id));
                indexed_live.get(*id) != Some(&(entry.fingerprint.clone(), flag))
            })
            .collect();
        live_changes.sort_by(|a, b| a.0.cmp(b.0));
        let live_deletes: Vec<&String> = indexed_live.keys().filter(|id| !live.contains_key(*id)).collect();
        let has_writes = !persistent_changes.is_empty()
            || !persistent_deletes.is_empty()
            || !live_changes.is_empty()
            || !live_deletes.is_empty();
        let mut next_main: i64 = ready
            .db
            .query_row("SELECT global_generation FROM search_state WHERE singleton = 1", [], |row| row.get(0))
            .map_err(sql_failed)?;
        let main_changed = !persistent_changes.is_empty() || !persistent_deletes.is_empty();
        if main_changed {
            next_main += 1;
        }
        let mut next_local = ready.local_generation;
        let live_generations: Vec<i64> = live_changes
            .iter()
            .map(|_| {
                next_local = next_local.max(next_main) + 1;
                next_local
            })
            .collect();
        // An aborted search commits nothing.
        aborted(cancel)?;
        if has_writes {
            let write = |db: &Connection| -> rusqlite::Result<()> {
                db.execute_batch("BEGIN IMMEDIATE")?;
                let result = (|| {
                    for id in &persistent_deletes {
                        delete_session(db, false, id)?;
                    }
                    for (revision, entry) in &persistent_changes {
                        replace_session(db, false, entry, &[Sql::Text((*revision).clone()), Sql::Integer(next_main)])?;
                    }
                    if main_changed {
                        db.execute("UPDATE search_state SET global_generation = ? WHERE singleton = 1", [next_main])?;
                    }
                    for id in &live_deletes {
                        delete_session(db, true, id)?;
                    }
                    for ((id, entry), generation) in live_changes.iter().zip(&live_generations) {
                        let flag = i64::from(persisted.contains_key(*id));
                        replace_session(
                            db,
                            true,
                            entry,
                            &[Sql::Text(entry.fingerprint.clone()), Sql::Integer(flag), Sql::Integer(*generation)],
                        )?;
                    }
                    db.execute_batch("COMMIT")
                })();
                if result.is_err() {
                    let _ = db.execute_batch("ROLLBACK");
                }
                result
            };
            write(&ready.db).map_err(sql_failed)?;
            ready.global_generation += 1;
        }
        ready.local_generation = next_local;
        Ok(())
    }
}

impl SessionSearchProvider for SqliteSearch {
    fn search_sessions(&self, request: &SearchRequest) -> Result<SearchPage, QueryError> {
        self.search(request)
    }

    /// The same index, store and configuration without the live writers: a
    /// handle a blocking job may own (thread policy layer A). Its searches
    /// read live Sessions only from the request's [`LiveView`].
    fn detached(&self) -> Option<Arc<dyn SessionSearchProvider>> {
        Some(Arc::new(Self {
            config: self.config.clone(),
            store: self.store.clone(),
            live: None,
            instance: self.instance.clone(),
            state: self.state.clone(),
        }))
    }
}

fn delete_session(db: &Connection, live: bool, id: &str) -> rusqlite::Result<()> {
    let (docs, sessions) = if live { ("temp.live_docs", "temp.live_sessions") } else { ("persisted_docs", "persisted_sessions") };
    db.execute(&format!("DELETE FROM {docs} WHERE session_id = ?"), [id])?;
    db.execute(&format!("DELETE FROM {sessions} WHERE id = ?"), [id])?;
    Ok(())
}

/// `_replacePersistedSession` / `_replaceLiveSession`.
fn replace_session(db: &Connection, live: bool, entry: &Observed, tail: &[Sql]) -> rusqlite::Result<()> {
    let id = text_of(&entry.header.id);
    delete_session(db, live, &id)?;
    let header = &entry.header;
    let mut values = vec![
        Sql::Text(id.clone()),
        Sql::Integer(header.version as i64),
        Sql::Integer(header.created_at as i64),
        header.cwd.as_ref().map_or(Sql::Null, |cwd| Sql::Text(text_of(cwd))),
        header.parent.as_ref().map_or(Sql::Null, |parent| Sql::Text(text_of(parent))),
        if header.seeded { Sql::Integer(entry.inherited as i64) } else { Sql::Null },
        // Rust headers default delegationDepth to 0; the original stores the absent field as NULL.
        if header.delegation_depth == 0 { Sql::Null } else { Sql::Integer(header.delegation_depth as i64) },
        header.agent_preset.as_ref().map_or(Sql::Null, |preset| Sql::Text(text_of(preset))),
    ];
    values.extend_from_slice(tail);
    let (sessions, docs, columns) = if live {
        ("temp.live_sessions", "temp.live_docs", "fingerprint, persisted, generation")
    } else {
        ("persisted_sessions", "persisted_docs", "revision, generation")
    };
    let marks = vec!["?"; values.len()].join(", ");
    db.execute(
        &format!(
            "INSERT INTO {sessions} (id, version, created_at, cwd, parent_session, seed_length, delegation_depth, agent_preset, {columns}) VALUES ({marks})"
        ),
        params_from_iter(values),
    )?;
    let mut insert = db.prepare(&format!(
        "INSERT INTO {docs} (text, session_id, seq, type, time, surface, codepoint_length) VALUES (?, ?, ?, ?, ?, ?, ?)"
    ))?;
    for document in &entry.documents {
        let text = documents::sanitize(&document.text);
        let length = text.chars().count() as i64;
        insert.execute(rusqlite::params![
            text,
            id,
            document.seq as i64,
            document.event_type,
            document.time,
            document.surface,
            length
        ])?;
    }
    Ok(())
}

const DERIVED_USER_TABLES: [&str; 8] = [
    "search_state",
    "persisted_sessions",
    "persisted_docs",
    "persisted_docs_data",
    "persisted_docs_idx",
    "persisted_docs_content",
    "persisted_docs_docsize",
    "persisted_docs_config",
];

/// `openSearchDatabase`.
fn open_database(path: &str, journal_mode: &str) -> Result<Ready, String> {
    let actual = if path == ":memory:" {
        path.to_string()
    } else {
        let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
        if let Some(parent) = absolute.parent() {
            let mut builder = std::fs::DirBuilder::new();
            builder.recursive(true);
            // The original's `mode: 0o700` only has meaning on Unix; Windows keeps the default ACL.
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(parent).map_err(|e| e.to_string())?;
        }
        {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(&absolute) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        absolute.to_string_lossy().into_owned()
    };
    let db = Connection::open(&actual).map_err(|e| e.to_string())?;
    let fail = |e: rusqlite::Error| e.to_string();
    let application_id: i64 = db.query_row("PRAGMA application_id", [], |row| row.get(0)).map_err(fail)?;
    let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0)).map_err(fail)?;
    let tables: Vec<String> = {
        let mut statement = db
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT GLOB 'sqlite_*' ORDER BY name")
            .map_err(fail)?;
        let rows = statement.query_map([], |row| row.get(0)).map_err(fail)?;
        rows.collect::<Result<_, _>>().map_err(fail)?
    };
    if application_id != 0 && application_id != APPLICATION_ID {
        return Err(format!("session-search database at \"{actual}\" belongs to another application"));
    }
    if application_id == 0 && !tables.is_empty() {
        return Err(format!("session-search database at \"{actual}\" is not an empty or recognized derived index"));
    }
    if application_id == APPLICATION_ID {
        let unknown: Vec<&str> = tables.iter().map(String::as_str).filter(|t| !DERIVED_USER_TABLES.contains(t)).collect();
        if !unknown.is_empty() {
            return Err(format!(
                "session-search database at \"{actual}\" has unrecognized user tables: {}",
                unknown.join(", ")
            ));
        }
        if version != SCHEMA_VERSION {
            for name in &tables {
                db.execute_batch(&format!("DROP TABLE IF EXISTS \"{}\"", name.replace('"', "\"\""))).map_err(fail)?;
            }
            db.execute_batch("PRAGMA user_version = 0").map_err(fail)?;
        }
    }
    let _: String = db
        .query_row(&format!("PRAGMA journal_mode = {}", journal_mode.to_uppercase()), [], |row| row.get(0))
        .map_err(fail)?;
    db.execute_batch(&format!(
        "PRAGMA application_id = {APPLICATION_ID};
        CREATE TABLE IF NOT EXISTS search_state (
          singleton         INTEGER PRIMARY KEY CHECK (singleton = 1),
          global_generation INTEGER NOT NULL
        ) STRICT;
        INSERT OR IGNORE INTO search_state (singleton, global_generation) VALUES (1, 0);
        CREATE TABLE IF NOT EXISTS persisted_sessions (
          id TEXT PRIMARY KEY, version INTEGER NOT NULL, created_at INTEGER NOT NULL, cwd TEXT,
          parent_session TEXT, seed_length INTEGER, delegation_depth INTEGER, agent_preset TEXT,
          revision TEXT NOT NULL, generation INTEGER NOT NULL
        ) STRICT;
        CREATE VIRTUAL TABLE IF NOT EXISTS persisted_docs USING fts5(
          text, session_id UNINDEXED, seq UNINDEXED, type UNINDEXED, time UNINDEXED, surface UNINDEXED,
          codepoint_length UNINDEXED, tokenize = 'unicode61'
        );
        PRAGMA user_version = {SCHEMA_VERSION};
        CREATE TEMP TABLE IF NOT EXISTS live_sessions (
          id TEXT PRIMARY KEY, version INTEGER NOT NULL, created_at INTEGER NOT NULL, cwd TEXT,
          parent_session TEXT, seed_length INTEGER, delegation_depth INTEGER, agent_preset TEXT,
          fingerprint TEXT NOT NULL, persisted INTEGER NOT NULL CHECK (persisted IN (0, 1)),
          generation INTEGER NOT NULL
        ) STRICT;
        CREATE VIRTUAL TABLE IF NOT EXISTS temp.live_docs USING fts5(
          text, session_id UNINDEXED, seq UNINDEXED, type UNINDEXED, time UNINDEXED, surface UNINDEXED,
          codepoint_length UNINDEXED, tokenize = 'unicode61'
        );"
    ))
    .map_err(fail)?;
    let generation: i64 = db
        .query_row("SELECT global_generation FROM search_state WHERE singleton = 1", [], |row| row.get(0))
        .map_err(fail)?;
    Ok(Ready { db, global_generation: generation, local_generation: generation })
}

/// A validated `SessionSearchRequest` (`NormalizedSessionRequest`).
pub(crate) struct Normalized {
    query: String,
    session_filters: Vec<SessionFilter>,
    event_filters: Vec<EventFilter>,
    limit: u64,
    cursor: Option<String>,
}

fn invalid_filter(message: impl Into<String>) -> QueryError {
    QueryError::new(INVALID_FILTER, message)
}

fn unknown_kind(kind: &Option<String>) -> String {
    match kind {
        Some(kind) => format!("\"{kind}\""),
        None => "(missing)".into(),
    }
}

fn check_range(name: &str, from: Option<f64>, to: Option<f64>) -> Result<(), QueryError> {
    if from.is_some_and(|n| !n.is_finite()) {
        return Err(invalid_filter(format!("session {name} filter from must be finite")));
    }
    if to.is_some_and(|n| !n.is_finite()) {
        return Err(invalid_filter(format!("session {name} filter to must be finite")));
    }
    if let (Some(from), Some(to)) = (from, to) {
        if from > to {
            return Err(invalid_filter(format!("session {name} filter from must be less than or equal to to")));
        }
    }
    Ok(())
}

fn check_values(name: &str, values: &[String], allowed: &[&str]) -> Result<(), QueryError> {
    match values.iter().find(|v| !allowed.contains(&v.as_str())) {
        Some(value) => Err(invalid_filter(format!("session {name} filter contains unknown value \"{value}\""))),
        None => Ok(()),
    }
}

/// `normalizeSessionRequest`.
pub(crate) fn normalize_request(request: &SearchRequest, config: &Config) -> Result<Normalized, QueryError> {
    for filter in &request.session_filters {
        match filter {
            SessionFilter::CreatedAt { from, to } => check_range("created-at", *from, *to)?,
            SessionFilter::Availability(values) => check_values("availability", values, &["live", "persisted"])?,
            SessionFilter::Unknown(kind) => {
                return Err(invalid_filter(format!("session unknown filter kind {}", unknown_kind(kind))))
            }
            _ => {}
        }
    }
    for filter in &request.event_filters {
        match filter {
            EventFilter::Text(_) => {
                return Err(invalid_filter("session-search metadata filters do not accept text clauses"))
            }
            EventFilter::Unknown(kind) => {
                return Err(invalid_filter(format!("session filter contains unknown kind {}", unknown_kind(kind))))
            }
            _ => {}
        }
    }
    for filter in &request.event_filters {
        match filter {
            EventFilter::Seq { from, to } => check_range("seq", *from, *to)?,
            EventFilter::Time { from, to } => check_range("time", *from, *to)?,
            EventFilter::Surface(values) => check_values("surface", values, &["current", "shadowed", "log-only"])?,
            _ => {}
        }
    }
    let query: String = {
        let words: Vec<&str> = request.query.split(documents::js_space).filter(|w| !w.is_empty()).collect();
        words.join(" ")
    };
    if query.is_empty() {
        return Err(QueryError::new("SESSION_QUERY_INVALID_QUERY", "session-search query must contain non-whitespace text"));
    }
    if query.contains('\0') {
        return Err(QueryError::new("SESSION_QUERY_INVALID_QUERY", "session-search query must not contain NUL"));
    }
    let max_limit = config.max_limit.min(SQLITE_MAX_PAGE_LIMIT);
    let limit = request.limit.unwrap_or(config.default_limit as f64);
    if limit.fract() != 0.0 || limit.abs() > MAX_SAFE_INTEGER || limit < 1.0 || limit > max_limit as f64 {
        return Err(QueryError::new(
            "SESSION_QUERY_INVALID_LIMIT",
            format!("session-search limit must be an integer between 1 and {max_limit}"),
        ));
    }
    Ok(Normalized {
        query: documents::sanitize(&query),
        session_filters: request.session_filters.clone(),
        event_filters: request.event_filters.clone(),
        limit: limit as u64,
        cursor: request.cursor.clone(),
    })
}

/// `requestFingerprint` for the sessions scope (an opaque cursor binding).
/// `canonicalFilters`: each filter's values sorted (null first), then the
/// filters sorted, so equivalent requests share one cursor binding.
fn fingerprint(request: &Normalized) -> String {
    fn canonical<T: std::fmt::Debug>(filters: impl Iterator<Item = T>) -> Vec<String> {
        let mut out: Vec<String> = filters.map(|f| format!("{f:?}")).collect();
        out.sort();
        out
    }
    fn sorted<T: Ord + Clone>(values: &[T]) -> Vec<T> {
        let mut values = values.to_vec();
        values.sort();
        values
    }
    let sessions = request.session_filters.iter().map(|filter| match filter {
        SessionFilter::Id(values) => SessionFilter::Id(sorted(values)),
        SessionFilter::Cwd(values) => SessionFilter::Cwd(sorted(values)),
        SessionFilter::Parent(values) => SessionFilter::Parent(sorted(values)),
        SessionFilter::Availability(values) => SessionFilter::Availability(sorted(values)),
        other => other.clone(),
    });
    let events = request.event_filters.iter().map(|filter| match filter {
        EventFilter::Type(values) => EventFilter::Type(sorted(values)),
        EventFilter::Surface(values) => EventFilter::Surface(sorted(values)),
        other => other.clone(),
    });
    serde_json::json!({
        "scope": "sessions",
        "query": request.query,
        "sessionFilters": canonical(sessions),
        "eventFilters": canonical(events),
        "limit": request.limit,
    })
    .to_string()
}

#[derive(serde::Serialize, serde::Deserialize)]
struct CursorPayload {
    version: u64,
    instance: String,
    scope: String,
    fingerprint: String,
    generation: String,
    offset: u64,
}

fn encode_cursor(instance: &str, fingerprint: &str, generation: &str, offset: u64) -> String {
    let payload = CursorPayload {
        version: 1,
        instance: instance.into(),
        scope: "sessions".into(),
        fingerprint: fingerprint.into(),
        generation: generation.into(),
        offset,
    };
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).unwrap_or_default())
}

fn decode_cursor(cursor: &str, instance: &str, fingerprint: &str, generation: &str) -> Result<u64, QueryError> {
    let invalid = || QueryError::new("SESSION_QUERY_INVALID_CURSOR", "session-search cursor is invalid");
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(cursor.trim_end_matches('='))
        .map_err(|_| invalid())?;
    let payload: CursorPayload = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if payload.version != 1
        || payload.instance != instance
        || payload.scope != "sessions"
        || payload.fingerprint != fingerprint
        || payload.offset > MAX_SAFE_INTEGER as u64
    {
        return Err(invalid());
    }
    if payload.generation != generation {
        return Err(QueryError::new(
            "SESSION_QUERY_STALE_CURSOR",
            "session-search cursor is stale because its relevant corpus changed",
        ));
    }
    Ok(payload.offset)
}

struct Row {
    session_id: String,
    live: bool,
    persisted: bool,
    seq: u64,
    event_type: String,
    time: f64,
    surface: String,
    marked_text: String,
}

fn add_list(clauses: &mut Vec<String>, params: &mut Vec<Sql>, column: &str, values: &[String]) -> Result<(), QueryError> {
    if values.is_empty() {
        clauses.push("0".into());
        return Ok(());
    }
    portable(params.len() + values.len())?;
    params.extend(values.iter().cloned().map(Sql::Text));
    clauses.push(format!("{column} IN ({})", vec!["?"; values.len()].join(", ")));
    Ok(())
}

fn add_nullable_list(clauses: &mut Vec<String>, params: &mut Vec<Sql>, column: &str, values: &[Option<String>]) -> Result<(), QueryError> {
    if values.is_empty() {
        clauses.push("0".into());
        return Ok(());
    }
    let concrete: Vec<String> = values.iter().flatten().cloned().collect();
    let mut parts = Vec::new();
    if !concrete.is_empty() {
        portable(params.len() + concrete.len())?;
        parts.push(format!("{column} IN ({})", vec!["?"; concrete.len()].join(", ")));
        params.extend(concrete.into_iter().map(Sql::Text));
    }
    if values.iter().any(Option::is_none) {
        parts.push(format!("{column} IS NULL"));
    }
    clauses.push(format!("({})", parts.join(" OR ")));
    Ok(())
}

fn add_range(clauses: &mut Vec<String>, params: &mut Vec<Sql>, column: &str, from: Option<f64>, to: Option<f64>) -> Result<(), QueryError> {
    for (bound, op) in [(from, ">="), (to, "<=")] {
        if let Some(value) = bound {
            portable(params.len() + 1)?;
            clauses.push(format!("CAST({column} AS INTEGER) {op} ?"));
            params.push(if value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER { Sql::Integer(value as i64) } else { Sql::Real(value) });
        }
    }
    Ok(())
}

fn portable(count: usize) -> Result<(), QueryError> {
    if count > PORTABLE_VARIABLE_LIMIT {
        return Err(invalid_filter(format!(
            "session-search request exceeds SQLite's portable {PORTABLE_VARIABLE_LIMIT}-variable limit; reduce filter values"
        )));
    }
    Ok(())
}

fn predicate_budget(count: usize) -> Result<(), QueryError> {
    if count > FTS5_OUTER_PREDICATE_LIMIT {
        return Err(invalid_filter(format!(
            "session-search request exceeds the supported SQLite FTS5 outer-predicate budget of {FTS5_OUTER_PREDICATE_LIMIT}; reduce filters"
        )));
    }
    Ok(())
}

/// `buildSessionWhere` + `buildEventWhere` + `_querySessions`.
fn query_sessions(db: &Connection, request: &Normalized, offset: u64) -> Result<Vec<Row>, QueryError> {
    let expression = documents::quote(&request.query);
    let marker = FTS_HIGHLIGHT_START.to_string();
    let end = FTS_HIGHLIGHT_END.to_string();
    // The desktop always mounts its store, so persisted rows are visible.
    let mut params: Vec<Sql> = vec![
        Sql::Text(marker.clone()),
        Sql::Text(end.clone()),
        Sql::Text(expression.clone()),
        Sql::Integer(1),
        Sql::Integer(1),
        Sql::Text(marker.clone()),
        Sql::Text(end),
        Sql::Text(expression),
        Sql::Text(marker.clone()),
        Sql::Integer(marker.len() as i64),
    ];
    let mut session_clauses = Vec::new();
    for filter in &request.session_filters {
        match filter {
            SessionFilter::Id(values) => add_list(&mut session_clauses, &mut params, "session_id", values)?,
            SessionFilter::Cwd(values) => add_nullable_list(&mut session_clauses, &mut params, "cwd", values)?,
            SessionFilter::CreatedAt { from, to } => add_range(&mut session_clauses, &mut params, "created_at", *from, *to)?,
            SessionFilter::Parent(values) => add_nullable_list(&mut session_clauses, &mut params, "parent_session", values)?,
            SessionFilter::Availability(values) => {
                let unique: Vec<&String> = values.iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                match unique.as_slice() {
                    [] => session_clauses.push("0".into()),
                    [one] if one.as_str() == "live" => session_clauses.push("live = 1".into()),
                    [_] => session_clauses.push("persisted = 1".into()),
                    _ => {}
                }
            }
            SessionFilter::Unknown(_) => unreachable!("refused by normalize_request"),
        }
    }
    predicate_budget(session_clauses.len())?;
    let mut event_clauses = Vec::new();
    for filter in &request.event_filters {
        match filter {
            EventFilter::Seq { from, to } => add_range(&mut event_clauses, &mut params, "seq", *from, *to)?,
            EventFilter::Time { from, to } => add_range(&mut event_clauses, &mut params, "time", *from, *to)?,
            EventFilter::Type(values) => add_list(&mut event_clauses, &mut params, "type", values)?,
            EventFilter::Surface(values) => add_list(&mut event_clauses, &mut params, "surface", values)?,
            EventFilter::Text(_) | EventFilter::Unknown(_) => unreachable!("refused by normalize_request"),
        }
    }
    predicate_budget(event_clauses.len())?;
    predicate_budget(session_clauses.len() + event_clauses.len())?;
    let clauses: Vec<String> = session_clauses.into_iter().chain(event_clauses).collect();
    let filter = if clauses.is_empty() { String::new() } else { format!("WHERE {}", clauses.join(" AND ")) };
    params.push(Sql::Integer(request.limit as i64 + 1));
    params.push(Sql::Integer(offset as i64));
    portable(params.len())?;
    let sql = format!(
        "{SELECTED},
      filtered AS (
        SELECT * FROM matched {filter}
      ),
      ranked AS (
        SELECT *, ROW_NUMBER() OVER (
          PARTITION BY session_id
          ORDER BY match_count DESC, document_length ASC, time DESC, seq DESC
        ) AS event_rank
        FROM filtered
      )
      SELECT session_id, live, persisted, seq, type, time, surface, marked_text FROM ranked
      WHERE event_rank = 1
      ORDER BY match_count DESC, document_length ASC, time DESC, session_id ASC, seq DESC
      LIMIT ? OFFSET ?"
    );
    let failed = |e: rusqlite::Error| QueryError::new(INDEX_FAILED, format!("session-search query failed: {e}"));
    let mut statement = db.prepare(&sql).map_err(failed)?;
    let rows = statement
        .query_map(params_from_iter(params), |row| {
            Ok(Row {
                session_id: row.get(0)?,
                live: row.get::<_, i64>(1)? == 1,
                persisted: row.get::<_, i64>(2)? == 1,
                seq: row.get::<_, i64>(3)? as u64,
                event_type: row.get(4)?,
                time: row.get::<_, i64>(5)? as f64,
                surface: row.get(6)?,
                marked_text: row.get(7)?,
            })
        })
        .map_err(failed)?;
    rows.collect::<Result<_, _>>().map_err(failed)
}

const SELECTED: &str = "WITH candidates AS (
      SELECT
        pd.session_id AS session_id, ps.version AS version, ps.created_at AS created_at, ps.cwd AS cwd,
        ps.parent_session AS parent_session, ps.seed_length AS seed_length,
        ps.delegation_depth AS delegation_depth, ps.agent_preset AS agent_preset,
        0 AS live, 1 AS persisted,
        CAST(pd.seq AS INTEGER) AS seq, pd.type AS type, CAST(pd.time AS INTEGER) AS time, pd.surface AS surface,
        highlight(persisted_docs, 0, ?, ?) AS marked_text,
        CAST(pd.codepoint_length AS INTEGER) AS document_length
      FROM persisted_docs AS pd
      JOIN persisted_sessions AS ps ON ps.id = pd.session_id
      WHERE persisted_docs MATCH ?
        AND ? = 1
        AND NOT EXISTS (SELECT 1 FROM temp.live_sessions AS ls WHERE ls.id = pd.session_id)
      UNION ALL
      SELECT
        ld.session_id AS session_id, ls.version AS version, ls.created_at AS created_at, ls.cwd AS cwd,
        ls.parent_session AS parent_session, ls.seed_length AS seed_length,
        ls.delegation_depth AS delegation_depth, ls.agent_preset AS agent_preset,
        1 AS live, CASE WHEN ? = 1 THEN ls.persisted ELSE 0 END AS persisted,
        CAST(ld.seq AS INTEGER) AS seq, ld.type AS type, CAST(ld.time AS INTEGER) AS time, ld.surface AS surface,
        highlight(live_docs, 0, ?, ?) AS marked_text,
        CAST(ld.codepoint_length AS INTEGER) AS document_length
      FROM temp.live_docs AS ld
      JOIN temp.live_sessions AS ls ON ls.id = ld.session_id
      WHERE live_docs MATCH ?
    ), matched AS (
      SELECT *,
        (
          length(CAST(marked_text AS BLOB))
          - length(CAST(replace(marked_text, ?, '') AS BLOB))
        ) / ? AS match_count
      FROM candidates
    )";
