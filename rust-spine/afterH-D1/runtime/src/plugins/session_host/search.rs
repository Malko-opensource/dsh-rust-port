//! `session/search` (`list.ts` `ApiSessionList.search`, `normalizeSearchQuery`,
//! `truncateUnicodeCodePoints`): list-visible Sessions whose current
//! conversation messages match a literal query, at most 20 per page.
//!
//! The full-text index is a [`SessionSearchProvider`]; the desktop supplies
//! the SQLite engine in `session_query`, and another front end may supply its own.
use super::{error::HostError, SessionHost};
use crate::wire::WireText;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

/// The caller's `AbortSignal` for one search: listing, reconciliation and
/// pagination stop at their next check once it is set.
#[derive(Clone, Default)]
pub struct Cancel(Option<Arc<AtomicBool>>);

impl Cancel {
    pub fn new() -> Self {
        Self(Some(Arc::default()))
    }
    pub fn cancel(&self) {
        if let Some(flag) = &self.0 {
            flag.store(true, Ordering::Release);
        }
    }
    /// Whether both handles are the same entry.
    pub fn same(&self, other: &Cancel) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.as_ref().is_some_and(|flag| flag.load(Ordering::Acquire))
    }
}

impl std::fmt::Debug for Cancel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cancel({})", self.is_cancelled())
    }
}

/// Requests compare by their query terms; the token is not part of them.
impl PartialEq for Cancel {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// In-flight unary requests that a caller can cancel by id (the desktop's
/// `session_host_cancel`).
#[derive(Default)]
pub struct Cancellations(Mutex<HashMap<String, Cancel>>);

impl Cancellations {
    /// Register `id`; a cancel that arrived first is kept, so it still applies.
    pub fn begin(&self, id: &str) -> Cancel {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).entry(id.to_owned()).or_insert_with(Cancel::new).clone()
    }
    pub fn cancel(&self, id: &str) {
        self.cancel_entry(id);
    }
    /// [`Self::cancel`], returning the entry it marked: the running
    /// request's, or the one kept for a request still to begin.
    pub fn cancel_entry(&self, id: &str) -> Cancel {
        let entry = self.begin(id);
        entry.cancel();
        entry
    }
    pub fn end(&self, id: &str) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
    }
    /// Remove `id` only while it still holds `entry` (a later request that
    /// reused the id keeps its own).
    pub fn end_entry(&self, id: &str, entry: &Cancel) {
        let mut entries = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if entries.get(id).is_some_and(|current| current.same(entry)) {
            entries.remove(id);
        }
    }
}

/// `SESSION_SEARCH_RESULT_LIMIT`.
pub const RESULT_LIMIT: usize = 20;
/// `SESSION_SEARCH_SNIPPET_MAX_CODE_POINTS`.
pub const SNIPPET_MAX_CODE_POINTS: usize = 240;
const PROVIDER_CALL_LIMIT: usize = 100;
const QUERY_MAX_CHARS: usize = 500;
const MESSAGE_TYPES: [&str; 2] = ["user/message", "assistant/message"];

/// `SessionEventMetadataFilter` of a cross-session search.
#[derive(Debug, Clone, PartialEq)]
pub enum EventFilter {
    Seq { from: Option<f64>, to: Option<f64> },
    Time { from: Option<f64>, to: Option<f64> },
    Type(Vec<String>),
    Surface(Vec<String>),
    /// A literal text clause, which metadata filters refuse.
    Text(String),
    /// A kind this version does not know (`None` when the kind is missing).
    Unknown(Option<String>),
}

/// `SessionResultFilter`.
#[derive(Debug, Clone, PartialEq)]
pub enum SessionFilter {
    Id(Vec<String>),
    Cwd(Vec<Option<String>>),
    CreatedAt { from: Option<f64>, to: Option<f64> },
    Parent(Vec<Option<String>>),
    Availability(Vec<String>),
    /// A kind this version does not know (`None` when the kind is missing).
    Unknown(Option<String>),
}

/// `SessionSearchRequest`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchRequest {
    pub query: String,
    pub session_filters: Vec<SessionFilter>,
    pub event_filters: Vec<EventFilter>,
    pub limit: Option<f64>,
    pub cursor: Option<String>,
    pub cancel: Cancel,
    /// The live writers as observed on the host thread, when the engine runs off it.
    pub live: super::session_query::LiveInput,
}

/// `SessionEventSearchHit`.
#[derive(Debug, Clone, PartialEq)]
pub struct EventHit {
    pub session_id: String,
    pub seq: u64,
    pub event_type: String,
    pub time: f64,
    pub surface: String,
    pub snippet: String,
}

/// `SessionSearchHit` (the header is reduced to its id; the Host reads nothing else).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionHit {
    pub session_id: String,
    pub live: bool,
    pub persisted: bool,
    pub best_match: EventHit,
}

/// `SessionSearchPage<SessionSearchHit>`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchPage {
    pub items: Vec<SessionHit>,
    pub next_cursor: Option<String>,
}

/// `SessionQueryError`: a stable code and its message.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryError {
    pub code: &'static str,
    pub message: String,
}
impl QueryError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

/// The full-text search face of `sessionQuery` (`searchSessions`).
pub trait SessionSearchProvider: Send + Sync {
    fn search_sessions(&self, request: &SearchRequest) -> Result<SearchPage, QueryError>;

    /// A handle to the same engine that holds no host state (no live writer
    /// registry), for a blocking job; `None` keeps the search on the calling
    /// (host) thread.
    fn detached(&self) -> Option<Arc<dyn SessionSearchProvider>> {
        None
    }
}

/// `SessionSearchRequest` on the wire (strict codec).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchWire {
    pub query: WireText,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchItem {
    session_id: WireText,
    snippet: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchValue {
    items: Vec<SearchItem>,
    has_more: bool,
}

/// `String(error)` of the failures the original wraps as `session search failed: …`.
enum Failure {
    Query(QueryError),
    Plain(String),
}
impl Failure {
    fn text(&self) -> String {
        match self {
            // `SessionQueryError` is a `HarnessError`, whose `name` is the class name.
            Self::Query(error) => format!("SessionQueryError: {}", error.message),
            Self::Plain(message) => format!("Error: {message}"),
        }
    }
}

/// JavaScript `String.prototype.trim` whitespace and line terminators.
fn js_space(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn js_trim(units: &[u16]) -> &[u16] {
    let space = |u: &u16| char::from_u32(*u as u32).is_some_and(js_space);
    let start = units.iter().position(|u| !space(u)).unwrap_or(units.len());
    let end = units.iter().rposition(|u| !space(u)).map_or(start, |i| i + 1);
    &units[start..end]
}

/// `normalizeSearchQuery`.
pub fn normalize_search_query(query: &WireText) -> Result<WireText, HostError> {
    let normalized = js_trim(&query.0);
    if normalized.is_empty() {
        return Err(HostError::bad_request("session search query must not be empty"));
    }
    if normalized.len() > QUERY_MAX_CHARS {
        return Err(HostError::bad_request(format!(
            "session search query must contain at most {QUERY_MAX_CHARS} UTF-16 code units"
        )));
    }
    if normalized.contains(&0) {
        return Err(HostError::bad_request("session search query must not contain NUL"));
    }
    Ok(WireText(normalized.to_vec()))
}

/// `truncateUnicodeCodePoints`.
pub fn truncate_code_points(value: &str, maximum: usize) -> String {
    value.chars().take(maximum).collect()
}

impl SessionHost {
    /// `session/search`. Synchronous: the store and the engine run on the calling thread.
    pub fn search(&self, query: &WireText, cancel: &Cancel) -> Result<SearchValue, HostError> {
        let (query, provider) = self.search_start(query, cancel)?;
        let headers = self.headers().map_err(|error| search_failure(Failure::Plain(error), cancel))?;
        let live = super::session_query::LiveInput::default();
        collect(provider.as_ref(), visible(headers), &query, &live, cancel).map_err(|failure| search_failure(failure, cancel))
    }

    /// [`Self::search`] for a caller on the host thread. The live headers and
    /// the bound writers' documents ([`super::session_query::LiveView`]) are
    /// read here; the store listing and the engine's reconciliation and paging
    /// run on the blocking pool through the engine's detached handle (no live
    /// registry) with owned data.
    ///
    /// The original's `_observeStable` reads the live documents after its
    /// cold reads, and retries once when the set of live owners changed
    /// meanwhile. Here the view is taken before the job, so after the job:
    /// - changed live ownership retries once, then fails like the original;
    /// - a live Session that appended since its view searches again once with
    ///   a fresh view (that run's cold reads are already indexed, so its cut
    ///   is a short window old), and that result stands.
    pub async fn search_on_host(&self, query: &WireText, cancel: &Cancel) -> Result<SearchValue, HostError> {
        let (query, provider) = self.search_start(query, cancel)?;
        let Some(engine) = provider.detached() else {
            // An engine without a detached handle runs here, on the host thread.
            let headers = self.headers_on_host().await.map_err(|error| search_failure(Failure::Plain(error), cancel))?;
            let live = super::session_query::LiveInput::default();
            return collect(provider.as_ref(), visible(headers), &query, &live, cancel)
                .map_err(|failure| search_failure(failure, cancel));
        };
        let mut appended = false;
        for attempt in 0..3 {
            let headers = self.headers_on_host().await.map_err(|error| search_failure(Failure::Plain(error), cancel))?;
            let view = Arc::new(match &self.live {
                Some(live) => super::session_query::LiveView::observe(live),
                None => super::session_query::LiveView::empty(),
            });
            let live = super::session_query::LiveInput(Some(view.clone()));
            let (engine, query, job_cancel) = (engine.clone(), query.clone(), cancel.clone());
            let result = crate::offthread::blocking(move || collect(engine.as_ref(), visible(headers), &query, &live, &job_cancel)).await;
            let Some(registry) = &self.live else {
                return result.map_err(|failure| search_failure(failure, cancel));
            };
            if super::session_query::LiveView::bound_ids(registry) != *view.ids() {
                if attempt - usize::from(appended) >= 1 {
                    break;
                }
                continue;
            }
            if appended || view.same_cut(registry) {
                return result.map_err(|failure| search_failure(failure, cancel));
            }
            appended = true;
        }
        Err(search_failure(
            Failure::Query(QueryError::new(
                "SESSION_QUERY_PERSISTENCE_FAILED",
                "session-search persistence observation did not stabilize after one retry",
            )),
            cancel,
        ))
    }

    fn search_start(&self, query: &WireText, cancel: &Cancel) -> Result<(WireText, Arc<dyn SessionSearchProvider>), HostError> {
        if cancel.is_cancelled() {
            return Err(HostError::new("gateway/cancelled", "session search was aborted"));
        }
        let query = normalize_search_query(query)?;
        let provider = self.search.clone().ok_or_else(|| {
            HostError::internal(
                "session search is unavailable: this deployment does not mount @deepseek-ai/dsh-session-query",
            )
        })?;
        Ok((query, provider))
    }
}

fn search_failure(failure: Failure, cancel: &Cancel) -> HostError {
    match failure {
        _ if cancel.is_cancelled() => HostError::new("gateway/cancelled", "session search was aborted"),
        Failure::Query(error) if error.code == "SESSION_QUERY_ABORTED" => {
            HostError::new("gateway/cancelled", "session search was aborted")
        }
        failure => HostError::internal(format!("session search failed: {}", failure.text())),
    }
}

/// Subagent children and side conversations are not sidebar rows, so they take no result slot.
fn visible(headers: Vec<crate::session_files::Header>) -> HashMap<String, WireText> {
    headers
        .into_iter()
        .filter(|header| header.cwd.is_some() && header.origin.is_none())
        .map(|header| (String::from_utf16_lossy(&header.id.0), header.id))
        .collect()
}

/// The engine's pages, authorized against `visible`. Cold I/O only.
fn collect(
    provider: &dyn SessionSearchProvider,
    visible: HashMap<String, WireText>,
    query: &WireText,
    live: &super::session_query::LiveInput,
    cancel: &Cancel,
) -> Result<SearchValue, Failure> {
    if visible.is_empty() {
        return Ok(SearchValue { items: Vec::new(), has_more: false });
    }
    let query = String::from_utf16_lossy(&query.0);
    let mut authorized: Vec<SearchItem> = Vec::new();
    let mut accepted: HashSet<String> = HashSet::new();
    let mut seen_cursors: HashSet<String> = HashSet::new();
    let mut cursor: Option<String> = None;
    let mut calls = 0;
    let mut page_limit = RESULT_LIMIT;
    while authorized.len() <= RESULT_LIMIT {
        if cancel.is_cancelled() {
            return Err(Failure::Query(QueryError::new("SESSION_QUERY_ABORTED", "session-search aborted")));
        }
        if calls >= PROVIDER_CALL_LIMIT {
            return Err(Failure::Plain(format!(
                "session search provider exceeded the {PROVIDER_CALL_LIMIT}-call work budget"
            )));
        }
        calls += 1;
        let requested_cursor = cursor.clone();
        let requested_limit = page_limit;
        let request = SearchRequest {
            query: query.clone(),
            session_filters: Vec::new(),
            event_filters: vec![
                EventFilter::Type(MESSAGE_TYPES.iter().map(|t| t.to_string()).collect()),
                EventFilter::Surface(vec!["current".into()]),
            ],
            limit: Some(requested_limit as f64),
            cursor: requested_cursor.clone(),
            cancel: cancel.clone(),
            live: live.clone(),
        };
        let page = match provider.search_sessions(&request) {
            Ok(page) => page,
            Err(error) => {
                if requested_cursor.is_none() && error.code == "SESSION_QUERY_INVALID_LIMIT" && requested_limit > 1 {
                    page_limit = (requested_limit / 2).max(1);
                    continue;
                }
                if requested_cursor.is_some() && error.code == "SESSION_QUERY_STALE_CURSOR" {
                    authorized.clear();
                    accepted.clear();
                    seen_cursors.clear();
                    cursor = None;
                    continue;
                }
                return Err(Failure::Query(error));
            }
        };
        if page.items.len() > requested_limit {
            return Err(Failure::Plain(format!(
                "session search provider returned {} items; maximum is {requested_limit}",
                page.items.len()
            )));
        }
        for hit in page.items {
            if authorized.len() > RESULT_LIMIT {
                continue;
            }
            let best = &hit.best_match;
            let Some(session_id) = visible.get(&hit.session_id) else { continue };
            if best.session_id != hit.session_id
                || best.surface != "current"
                || !MESSAGE_TYPES.contains(&best.event_type.as_str())
                || accepted.contains(&hit.session_id)
            {
                continue;
            }
            accepted.insert(hit.session_id.clone());
            authorized.push(SearchItem {
                session_id: session_id.clone(),
                snippet: truncate_code_points(&best.snippet, SNIPPET_MAX_CODE_POINTS),
            });
        }
        if let Some(next) = &page.next_cursor {
            if !seen_cursors.insert(next.clone()) {
                return Err(Failure::Plain("session search provider repeated a continuation cursor".into()));
            }
        }
        if authorized.len() > RESULT_LIMIT || page.next_cursor.is_none() {
            break;
        }
        cursor = page.next_cursor;
    }
    let has_more = authorized.len() > RESULT_LIMIT;
    authorized.truncate(RESULT_LIMIT);
    Ok(SearchValue { items: authorized, has_more })
}
