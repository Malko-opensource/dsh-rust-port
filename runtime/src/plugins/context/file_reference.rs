//! `@deepseek-ai/dsh-file-reference` (the `fileReferences` seam and the `@`
//! token grammar) and `@deepseek-ai/dsh-file-reference-local` (the local
//! workspace index), packages/context/file-reference{,-local}.
//!
//! Known differences: the index builds synchronously on the caller's first
//! bare query (the original shares one asynchronous traversal and lets a
//! cancelled caller stop waiting). The prompt section is installed, as in the
//! original, on the agents live at activation and on every agent announced
//! later, each through an agent-scoped fiber that waits for `systemPrompt`.
use crate::plugin_host::registries::agents::{AgentCreated, AgentDisposed, SessionEvent};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::SectionLifecycle;
use crate::plugin_host::{BoxFuture, Context, Fiber, ServiceBridge};
use crate::plugins::fs::paths;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// `FILE_REFERENCE_PROMPT`.
pub const FILE_REFERENCE_PROMPT: &str = "Tokens prefixed with @ are paths the user explicitly referenced. Relative paths resolve from the workspace root; absolute paths identify files or directories on the host. A trailing slash marks a directory: list it when its contents matter. Anything else is a file: use the read tool when its contents are needed, and do not claim to have inspected it before reading. @\"...\" quotes a path containing spaces.";

/// The section's `retirement` notice.
pub const FILE_REFERENCE_RETIREMENT: &str = "The instructions for context:file-reference no longer apply.";

/// `agent.ctx.inject(['systemPrompt'], ...)` of `installPrompt`: the
/// guidance section in one agent's scope, applied once `systemPrompt` is
/// available there.
struct PromptGuidance;

impl Plugin for PromptGuidance {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-file-reference-local:prompt"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        prompt.section_with(
            ctx,
            PromptSection {
                name: "context:file-reference".into(),
                order: crate::plugins::core::section_order("FILE_REFERENCE")?,
                text: Text::Static(FILE_REFERENCE_PROMPT.into()),
                interpolate: false,
            },
            SectionLifecycle {
                retirement: Some(FILE_REFERENCE_RETIREMENT.into()),
                ..SectionLifecycle::default()
            },
        )?;
        Ok(())
    }
}

/// Service name.
pub const SERVICE: &str = "fileReferences";

/// `FileReferenceCandidate['kind']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateKind {
    File,
    Directory,
}

/// One path-only completion candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileReferenceCandidate {
    pub path: String,
    pub kind: CandidateKind,
}

impl FileReferenceCandidate {
    pub fn to_json(&self) -> Value {
        json!({"path": self.path, "kind": if self.kind == CandidateKind::File { "file" } else { "directory" }})
    }
}

/// The active `@` token at the cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveAtToken {
    pub prefix: String,
    pub query: String,
    pub quoted: bool,
}

/// `activeAtToken(line, cursorCol)`; `cursor_col` counts UTF-16 units.
pub fn active_at_token(line: &str, cursor_col: usize) -> Option<ActiveAtToken> {
    let units: Vec<u16> = line.encode_utf16().collect();
    let before = String::from_utf16_lossy(&units[..cursor_col.min(units.len())]);
    // `(?:^|\s)(@"([^"]*))$` then `(?:^|\s)(@([^\s]*))$`, with the
    // JavaScript `\s` set.
    let space = crate::js_text::space_char;
    let token_start = |at: usize| at == 0 || before[..at].chars().next_back().is_some_and(space);
    if let Some(at) = before.rfind("@\"") {
        let query = &before[at + 2..];
        if !query.contains('"') && token_start(at) {
            return Some(ActiveAtToken {
                prefix: before[at..].into(),
                query: query.into(),
                quoted: true,
            });
        }
    }
    // The only candidate start is the first character after the last
    // whitespace: `[^\s]*$` reaches the end and the token is whitespace-bounded.
    let at = before.char_indices().filter(|(_, c)| space(*c)).last().map_or(0, |(i, c)| i + c.len_utf8());
    if !before[at..].starts_with('@') {
        return None;
    }
    let query = &before[at + 1..];
    Some(ActiveAtToken {
        prefix: before[at..].into(),
        query: query.into(),
        quoted: false,
    })
}

/// `formatFileMention`.
pub fn format_file_mention(candidate: &FileReferenceCandidate, preserve_quote: bool) -> Option<String> {
    let path = match candidate.kind {
        CandidateKind::Directory => format!("{}/", candidate.path),
        CandidateKind::File => candidate.path.clone(),
    };
    if path.chars().any(|c| (c as u32) <= 0x1f || (0x7f..=0x9f).contains(&(c as u32)) || c == '"') {
        return None;
    }
    if !(preserve_quote || path.chars().any(crate::js_text::space_char)) {
        return Some(format!("@{path}"));
    }
    Some(match candidate.kind {
        CandidateKind::Directory => format!("@\"{path}"),
        CandidateKind::File => format!("@\"{path}\""),
    })
}

/// The `fileReferences` capability.
pub trait FileReferences: Send + Sync {
    fn list<'a>(
        &'a self,
        agent: &'a AgentRef,
        query: &'a str,
        signal: Signal,
    ) -> BoxFuture<'a, Result<Vec<FileReferenceCandidate>, String>>;
}

/// The stored form of the service.
pub type FileReferenceService = Arc<dyn FileReferences>;

/// The provider visible from `ctx`.
pub fn file_references(ctx: &Context) -> Option<FileReferenceService> {
    ctx.get::<FileReferenceService>(SERVICE).map(|service| (*service).clone())
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// Defaults of `search.ts`.
pub const DEFAULT_MAX_RESULTS: usize = 20;
pub const DEFAULT_MAX_ENTRIES: usize = 50_000;
pub const DEFAULT_EXCLUDED_DIRECTORIES: [&str; 15] = [
    ".git", "node_modules", "dist", "build", "out", "coverage", "target", ".next", ".nuxt", ".turbo", ".venv",
    "__pycache__", ".pytest_cache", ".mypy_cache", ".gradle",
];

/// Resolved search limits.
#[derive(Clone, Debug, PartialEq)]
pub struct FileSearchConfig {
    pub max_results: usize,
    pub max_entries: usize,
    pub excluded_directories: Vec<String>,
}

impl FileSearchConfig {
    /// The schema plus `validateConfig` of file-reference-local.
    pub fn parse(config: &Value) -> Result<Self, String> {
        let positive = |name: &str, default: usize| -> Result<usize, String> {
            match config.get(name) {
                None | Some(Value::Null) => Ok(default),
                Some(Value::Number(n)) => {
                    let value = n.as_f64().unwrap_or(f64::NAN);
                    if value.fract() != 0.0 {
                        return Err(format!("$.{name} expected number multiple of 1 but got {}", crate::plugins::fs::schema::js_number(value)));
                    }
                    if value < 1.0 {
                        return Err(format!("$.{name} expected number >= 1 but got {}", crate::plugins::fs::schema::js_number(value)));
                    }
                    if value > 9_007_199_254_740_991.0 {
                        return Err(format!("file-reference-local: {name} must be a positive safe integer"));
                    }
                    Ok(value as usize)
                }
                Some(other) => Err(format!("$.{name} expected number but got {other}")),
            }
        };
        let excluded = match config.get("excludedDirectories") {
            None | Some(Value::Null) => DEFAULT_EXCLUDED_DIRECTORIES.iter().map(|s| s.to_string()).collect(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .ok_or("$.excludedDirectories expected string")?,
            Some(other) => return Err(format!("$.excludedDirectories expected array but got {other}")),
        };
        if excluded.iter().any(|name| name.is_empty() || name.contains(['/', '\\'])) {
            return Err("file-reference-local: excludedDirectories entries must be non-empty directory basenames".into());
        }
        Ok(Self {
            max_results: positive("maxResults", DEFAULT_MAX_RESULTS)?,
            max_entries: positive("maxEntries", DEFAULT_MAX_ENTRIES)?,
            excluded_directories: excluded,
        })
    }
}

fn aborted(signal: &Signal) -> Result<(), String> {
    if *signal.borrow() {
        return Err(crate::plugins::context::instructions::files::ABORTED.into());
    }
    Ok(())
}

struct Entry {
    name: String,
    directory: bool,
    file: bool,
}

/// `readdir(withFileTypes)` sorted by name (UTF-16 order), without following links.
fn read_dir_sorted(path: &str) -> std::io::Result<Vec<Entry>> {
    let mut entries: Vec<Entry> = std::fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| {
            let kind = entry.file_type().ok();
            Entry {
                name: entry.file_name().to_string_lossy().into_owned(),
                directory: kind.is_some_and(|k| k.is_dir()),
                file: kind.is_some_and(|k| k.is_file()),
            }
        })
        .collect();
    entries.sort_by(|a, b| a.name.encode_utf16().cmp(b.name.encode_utf16()));
    Ok(entries)
}

/// Cached index of one agent workspace (`WorkspaceFileSearch`).
pub struct WorkspaceFileSearch {
    shared: Arc<SearchShared>,
}

pub struct SearchShared {
    root: String,
    config: FileSearchConfig,
    excluded: HashSet<String>,
    state: Mutex<SearchState>,
}

impl std::ops::Deref for WorkspaceFileSearch {
    type Target = SearchShared;
    fn deref(&self) -> &SearchShared {
        &self.shared
    }
}

type ScanResult = Result<Vec<FileReferenceCandidate>, String>;

/// One shared traversal (`IndexGeneration`): every waiting caller reads the
/// same result; disposal aborts it.
#[derive(Default)]
struct Generation {
    result: Mutex<Option<ScanResult>>,
    ready: std::sync::Condvar,
    abort: std::sync::atomic::AtomicBool,
}

#[derive(Default)]
struct SearchState {
    settled: Option<(Vec<FileReferenceCandidate>, u64)>,
    invalidations: u64,
    disposed: bool,
    generation: Option<Arc<Generation>>,
}

/// `waitForPromise`: the shared traversal's result, or this caller's abort.
fn wait_for(generation: &Generation, signal: &Signal) -> ScanResult {
    let mut result = generation.result.lock().unwrap();
    loop {
        if let Some(result) = result.as_ref() {
            return result.clone();
        }
        aborted(signal)?;
        result = generation.ready.wait_timeout(result, std::time::Duration::from_millis(10)).unwrap().0;
    }
}

impl WorkspaceFileSearch {
    pub fn new(root: &str, config: FileSearchConfig) -> Self {
        Self {
            shared: Arc::new(SearchShared {
                excluded: config.excluded_directories.iter().cloned().collect(),
                root: root.into(),
                config,
                state: Mutex::default(),
            }),
        }
    }

    /// Ranked candidates for one token query.
    pub fn list(&self, raw_query: &str, signal: &Signal) -> Result<Vec<FileReferenceCandidate>, String> {
        aborted(signal)?;
        if self.state.lock().unwrap().disposed {
            return Ok(vec![]);
        }
        let query = raw_query.replace('\\', "/");
        let slash = query.rfind('/');
        if query.is_empty() || slash.is_some() {
            let (directory, fragment) = match slash {
                None => ("", ""),
                Some(index) => (&query[..=index], &query[index + 1..]),
            };
            return self.list_directory(directory, fragment, signal);
        }
        let indexed = self.index_for(signal)?;
        let visible: Vec<FileReferenceCandidate> =
            indexed.into_iter().filter(|candidate| visible_for_global_query(&candidate.path, &query)).collect();
        Ok(rank_candidates(&visible, &query, self.config.max_results))
    }

    /// Mark the index stale.
    pub fn invalidate(&self) {
        self.state.lock().unwrap().invalidations += 1;
    }

    /// Make later queries return no candidates and abort a running traversal.
    pub fn dispose(&self) {
        let mut state = self.state.lock().unwrap();
        if state.disposed {
            return;
        }
        state.disposed = true;
        if let Some(generation) = state.generation.take() {
            generation.abort.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        state.settled = None;
    }

    /// `indexFor`: only the first query waits for a traversal; afterwards a
    /// stale index answers at once while one shared refresh runs behind it.
    fn index_for(&self, signal: &Signal) -> Result<Vec<FileReferenceCandidate>, String> {
        let (settled, invalidations) = {
            let state = self.state.lock().unwrap();
            (state.settled.clone(), state.invalidations)
        };
        match settled {
            None => wait_for(&self.ensure_index(), signal),
            Some((entries, started)) => {
                if started < invalidations {
                    // A refresh failure is not this caller's error: the stale
                    // entries answer and the next bare query retries.
                    self.ensure_index();
                }
                Ok(entries)
            }
        }
    }

    /// `ensureIndex`: join the running traversal or start one in the background.
    fn ensure_index(&self) -> Arc<Generation> {
        let mut state = self.state.lock().unwrap();
        if let Some(generation) = &state.generation {
            return generation.clone();
        }
        let generation = Arc::new(Generation::default());
        let started_at = state.invalidations;
        state.generation = Some(generation.clone());
        drop(state);
        let shared = self.shared.clone();
        let running = generation.clone();
        let task = move || {
            let result = shared.scan(&|| running.abort.load(std::sync::atomic::Ordering::SeqCst));
            {
                let mut state = shared.state.lock().unwrap();
                let current = state.generation.as_ref().is_some_and(|g| Arc::ptr_eq(g, &running));
                match &result {
                    Ok(entries) if !state.disposed => {
                        state.generation = None;
                        state.settled = Some((entries.clone(), started_at));
                    }
                    Err(_) if current => state.generation = None,
                    _ => {}
                }
            }
            *running.result.lock().unwrap() = Some(result);
            running.ready.notify_all();
        };
        if let Err(error) = std::thread::Builder::new().name("file-reference index".into()).spawn(task) {
            let mut state = self.state.lock().unwrap();
            if state.generation.as_ref().is_some_and(|g| Arc::ptr_eq(g, &generation)) {
                state.generation = None;
            }
            *generation.result.lock().unwrap() = Some(Err(error.to_string()));
        }
        generation
    }
}

impl SearchShared {
    fn scan(&self, abort: &dyn Fn() -> bool) -> Result<Vec<FileReferenceCandidate>, String> {
        let aborted = |_: &()| if abort() { Err("file search index disposed".to_owned()) } else { Ok(()) };
        let signal = &();
        let mut indexed = Vec::new();
        let mut directories: Vec<(String, String)> = vec![(self.root.clone(), String::new())];
        let mut cursor = 0;
        while cursor < directories.len() && indexed.len() < self.config.max_entries {
            aborted(signal)?;
            let (absolute, relative) = directories[cursor].clone();
            let entries = if cursor == 0 {
                read_dir_sorted(&absolute)
                    .map_err(|error| crate::plugins::spill::cleanup::error_text(&error, "scandir", std::path::Path::new(&absolute)))?
            } else {
                read_dir_sorted(&absolute).unwrap_or_default()
            };
            for entry in entries {
                aborted(signal)?;
                let path = if relative.is_empty() { entry.name.clone() } else { format!("{relative}/{}", entry.name) };
                if entry.directory {
                    if self.excluded.contains(&entry.name) {
                        continue;
                    }
                    indexed.push(FileReferenceCandidate { path: path.clone(), kind: CandidateKind::Directory });
                    directories.push((paths::join(&[&absolute, &entry.name]), path));
                } else if entry.file {
                    indexed.push(FileReferenceCandidate { path, kind: CandidateKind::File });
                }
                if indexed.len() >= self.config.max_entries {
                    break;
                }
            }
            cursor += 1;
        }
        Ok(indexed)
    }

    fn list_directory(&self, display: &str, fragment: &str, signal: &Signal) -> Result<Vec<FileReferenceCandidate>, String> {
        if display.split('/').any(|segment| self.excluded.contains(segment)) {
            return Ok(vec![]);
        }
        let Some(absolute) = resolve_display_directory(&self.root, display, signal)? else {
            return Ok(vec![]);
        };
        aborted(signal)?;
        let entries = read_dir_sorted(&absolute).unwrap_or_default();
        aborted(signal)?;
        let mut candidates = Vec::new();
        for entry in entries {
            if entry.name.starts_with('.') && !fragment.starts_with('.') {
                continue;
            }
            if entry.directory {
                if self.excluded.contains(&entry.name) {
                    continue;
                }
                candidates.push(FileReferenceCandidate { path: format!("{display}{}", entry.name), kind: CandidateKind::Directory });
            } else if entry.file {
                candidates.push(FileReferenceCandidate { path: format!("{display}{}", entry.name), kind: CandidateKind::File });
            }
        }
        Ok(rank_candidates(&candidates, fragment, self.config.max_results))
    }
}

/// The components of a root-relative path in the host separator, or `None`
/// when it leaves the root (`..`, `..<sep>…`, or a cross-volume absolute).
pub(crate) fn contained_segments<'a>(from_root: &'a str, sep: &str, absolute: bool) -> Option<Vec<&'a str>> {
    if from_root == ".." || from_root.starts_with(&format!("..{sep}")) || absolute {
        return None;
    }
    Some(from_root.split(sep).filter(|s| !s.is_empty()).collect())
}

fn resolve_display_directory(root: &str, display: &str, signal: &Signal) -> Result<Option<String>, String> {
    let resolved_root = paths::resolve(&[root]);
    let absolute = paths::resolve(&[&resolved_root, if display.is_empty() { "." } else { display }]);
    let from_root = paths::relative(&resolved_root, &absolute);
    // `path.sep` for both the containment test and the component walk: on
    // Windows `relative` yields `..\\x`, and every intermediate component must
    // be checked for links on its own.
    let Some(segments) = contained_segments(&from_root, paths::sep(), paths::is_absolute(&from_root)) else {
        return Ok(None);
    };
    let mut current = resolved_root;
    for segment in segments {
        aborted(signal)?;
        current = paths::join(&[&current, segment]);
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
            _ => {
                aborted(signal)?;
                return Ok(None);
            }
        }
    }
    Ok(Some(absolute))
}

fn visible_for_global_query(path: &str, query: &str) -> bool {
    if query.starts_with('.') || query.contains("/.") {
        return true;
    }
    !path.split('/').any(|segment| segment.starts_with('.'))
}

/// JS `toLowerCase` approximated by Unicode lowercase.
fn lower(text: &str) -> String {
    text.to_lowercase()
}

fn score(candidate: &FileReferenceCandidate, query: &str) -> Option<i64> {
    if query.is_empty() {
        return Some(0);
    }
    let path = lower(&candidate.path);
    let name = &path[path.rfind('/').map_or(0, |i| i + 1)..];
    let needle = lower(query);
    let bonus = if candidate.kind == CandidateKind::Directory { 25 } else { 0 };
    if name == needle {
        return Some(1_000 + bonus);
    }
    if name.starts_with(&needle) {
        return Some(900 + bonus);
    }
    if name.contains(&needle) {
        return Some(700 + bonus);
    }
    if path.contains(&needle) {
        return Some(500 + bonus);
    }
    subsequence(&path, &needle).map(|s| 300 + s + bonus)
}

/// `subsequenceScore`, with gaps counted in UTF-16 units like the original.
pub(crate) fn subsequence(target: &str, query: &str) -> Option<i64> {
    let target: Vec<u16> = target.encode_utf16().collect();
    let mut index = 0usize;
    let mut gap = 0i64;
    for character in query.chars() {
        let mut buffer = [0u16; 2];
        let needle = character.encode_utf16(&mut buffer);
        let found = (index..=target.len().saturating_sub(needle.len()))
            .find(|&at| target.len() >= at + needle.len() && target[at..at + needle.len()] == *needle)?;
        gap += (found - index) as i64;
        // `targetIndex = found + 1`: one UTF-16 unit, even after a surrogate pair.
        index = found + 1;
    }
    Some((100 - gap).max(0))
}

fn rank_candidates(candidates: &[FileReferenceCandidate], query: &str, limit: usize) -> Vec<FileReferenceCandidate> {
    let mut ranked: Vec<(FileReferenceCandidate, i64)> =
        candidates.iter().filter_map(|c| score(c, query).map(|s| (c.clone(), s))).collect();
    let kind_rank = |kind: CandidateKind| if kind == CandidateKind::Directory { 0 } else { 1 };
    let units = |s: &str| s.encode_utf16().count() as i64;
    ranked.sort_by(|(left, ls), (right, rs)| {
        rs.cmp(ls)
            .then(kind_rank(left.kind).cmp(&kind_rank(right.kind)))
            .then(if query.is_empty() { std::cmp::Ordering::Equal } else { units(&left.path).cmp(&units(&right.path)) })
            .then(left.path.encode_utf16().cmp(right.path.encode_utf16()))
    });
    ranked.into_iter().take(limit).map(|(candidate, _)| candidate).collect()
}

/// `LocalFileReferenceService`.
pub struct LocalFileReferences {
    ctx: Context,
    config: FileSearchConfig,
    searches: Mutex<HashMap<String, (String, Arc<WorkspaceFileSearch>)>>,
    prompts: Mutex<HashMap<String, Arc<Fiber>>>,
}

impl LocalFileReferences {
    fn install_prompt(&self, agent: &AgentRef) -> Result<(), String> {
        let id = agent.id();
        if self.prompts.lock().unwrap().contains_key(&id) {
            return Ok(());
        }
        let fiber = agent
            .context()
            .plugin(Arc::new(PromptGuidance), json!({}), Default::default())?;
        self.prompts.lock().unwrap().insert(id, fiber);
        Ok(())
    }

    fn release(&self, id: &str) {
        if let Some((_, search)) = self.searches.lock().unwrap().remove(id) {
            search.dispose();
        }
        let fiber = self.prompts.lock().unwrap().remove(id);
        if let Some(fiber) = fiber {
            fiber.stop(&self.ctx);
        }
    }
}

impl FileReferences for LocalFileReferences {
    fn list<'a>(
        &'a self,
        agent: &'a AgentRef,
        query: &'a str,
        signal: Signal,
    ) -> BoxFuture<'a, Result<Vec<FileReferenceCandidate>, String>> {
        Box::pin(async move {
            let cwd = match working_directory(&self.ctx) {
                Some(service) => service.ensure(agent, Some(signal.clone())).await?,
                None => agent.cwd(),
            };
            let search = {
                let mut searches = self.searches.lock().unwrap();
                let id = agent.id();
                match searches.get(&id) {
                    Some((cached, search)) if *cached == cwd => search.clone(),
                    previous => {
                        if let Some((_, old)) = previous {
                            old.dispose();
                        }
                        let search = Arc::new(WorkspaceFileSearch::new(&cwd, self.config.clone()));
                        searches.insert(id, (cwd.clone(), search.clone()));
                        search
                    }
                }
            };
            search.list(query, &signal)
        })
    }
}

/// Mount `@deepseek-ai/dsh-file-reference-local`.
pub fn apply_local(ctx: &Context, config: Value) -> Result<(), String> {
    let config = FileSearchConfig::parse(&config)?;
    let service = Arc::new(LocalFileReferences {
        ctx: ctx.clone(),
        config,
        searches: Mutex::default(),
        prompts: Mutex::default(),
    });
    // Agents live at activation get the section now (`ctx.agents.list()`).
    let agents = ctx
        .get::<crate::plugins::agent_loop::Agents>("agents")
        .ok_or("file-reference-local: the agents service has no list() in this build")?;
    for agent in agents.list() {
        service.install_prompt(&agent)?;
    }
    let created = service.clone();
    ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
        let result = created.install_prompt(&agent);
        Box::pin(async move { result })
    }))?;
    let disposed = service.clone();
    ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| disposed.release(&agent.id())))?;
    let events = service.clone();
    ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
        if event["type"] == "tool/result" {
            if let Some((_, search)) = events.searches.lock().unwrap().get(&agent.id()) {
                search.invalidate();
            }
        }
    }))?;
    let cleanup = service.clone();
    ctx.effect(move || {
        let ids: Vec<String> = cleanup.searches.lock().unwrap().keys().cloned().collect();
        let prompts: Vec<String> = cleanup.prompts.lock().unwrap().keys().cloned().collect();
        for id in ids.into_iter().chain(prompts) {
            cleanup.release(&id);
        }
    })?;
    let stored: FileReferenceService = service;
    ctx.provide(SERVICE, Arc::new(stored), Some(Arc::new(Opaque)))?;
    Ok(())
}
