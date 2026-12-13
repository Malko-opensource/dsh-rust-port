//! Workspace-relative entry discovery over one packaged ripgrep invocation.
use super::{
    absent, active, bad_request, contract as files_contract, internal, OfficeWorkspaceFiles,
};
pub use crate::wire_records::port_types_66fe058bd9a6::{
    T_WorkspaceFileSearchRequest as SearchRequest, T_WorkspaceFileSearchResult as SearchResult,
};
use crate::{
    js_text,
    office_preview::{CancelCheck, Failure, Result, Scope},
    remote_details::{
        D_workspace_file_not_directory_f_kind as RootKind, D_workspace_file_search_failed,
        RemoteDetails,
    },
    remote_failure::RemoteFailure,
    wire::WireText,
    wire_records::port_types_66fe058bd9a6::{
        N_26_T_WorkspaceFileSearchMatch_f_type as Kind, T_WorkspaceFileSearchMatch as Match,
    },
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    fs, io,
    path::Path,
    time::{Duration, Instant},
};

#[path = "search_contract.rs"]
mod contract;
#[path = "search_process.rs"]
mod process;
#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SearchLimits {
    pub max_results: f64,
    pub max_entries: f64,
    pub grace_ms: f64,
    pub timeout_ms: f64,
    pub stderr_max_bytes: f64,
}
impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            max_results: contract::MAX_RESULTS,
            max_entries: contract::MAX_ENTRIES,
            grace_ms: contract::GRACE_MS,
            timeout_ms: contract::TIMEOUT_MS,
            stderr_max_bytes: contract::STDERR_MAX_BYTES,
        }
    }
}
impl SearchLimits {
    pub fn validate(&self) -> std::result::Result<(), String> {
        for (name, value) in [
            ("maxResults", self.max_results),
            ("maxEntries", self.max_entries),
            ("graceMs", self.grace_ms),
            ("timeoutMs", self.timeout_ms),
            ("stderrMaxBytes", self.stderr_max_bytes),
        ] {
            if !value.is_finite()
                || value.fract() != 0.0
                || value < 1.0
                || (name.ends_with("Ms") && value > i32::MAX as f64)
            {
                return Err(format!("Invalid workspace search.{name}"));
            }
        }
        Ok(())
    }
}

fn failed(text: impl AsRef<str>) -> Failure {
    RemoteFailure {
        message: text.as_ref().into(),
        failure: RemoteDetails::workspace_file_search_failed(D_workspace_file_search_failed {}),
    }
    .into()
}

impl OfficeWorkspaceFiles {
    pub fn search(
        &self,
        scope: &Scope,
        request: &SearchRequest,
        cancelled: &CancelCheck<'_>,
    ) -> Result<SearchResult> {
        let query = js_text::trim(&request.f_query.0);
        if query.is_empty() {
            return Err(bad_request(contract::EMPTY_QUERY));
        }
        let root = self.current_root(scope, cancelled)?;
        let lookup = |e: io::Error| {
            if absent(&e) {
                super::list::missing(&scope.workspace_root)
            } else {
                internal(e)
            }
        };
        let resolved = dunce::canonicalize(&root);
        active(cancelled)?;
        let cwd = resolved.map_err(lookup)?;
        let info = fs::metadata(&cwd);
        active(cancelled)?;
        let meta = info.map_err(lookup)?;
        if !meta.is_dir() {
            let (kind, label) = if meta.is_file() {
                (RootKind::V2, "file")
            } else {
                (RootKind::V1, "other")
            };
            return Err(super::list::not_directory(
                &scope.workspace_root,
                kind,
                files_contract::not_regular(&scope.workspace_root, label),
            ));
        }
        let executable = self
            .search_executable
            .as_deref()
            .ok_or_else(|| failed(contract::NO_PROVIDER))?;
        let result = execute(
            executable,
            &cwd,
            request,
            query,
            &self.search_limits,
            cancelled,
        )?;
        self.current_root(scope, cancelled)?;
        Ok(result)
    }
}

fn execute(
    exe: &Path,
    cwd: &Path,
    request: &SearchRequest,
    query: &[u16],
    limits: &SearchLimits,
    cancelled: &CancelCheck<'_>,
) -> Result<SearchResult> {
    let deadline = Instant::now() + Duration::from_millis(limits.timeout_ms as u64);
    execute_until(exe, cwd, request, query, limits, cancelled, deadline)
}

fn execute_until(
    exe: &Path,
    cwd: &Path,
    request: &SearchRequest,
    query: &[u16],
    limits: &SearchLimits,
    cancelled: &CancelCheck<'_>,
    deadline: Instant,
) -> Result<SearchResult> {
    active(cancelled)?;
    let mut set = Matches::new(query, limits.max_entries);
    let run = process::run(
        exe,
        cwd,
        &arguments(request),
        limits,
        deadline,
        cancelled,
        |line| set.add(line),
    );
    // Search's failure handler checks the caller before the timer. Both are
    // checked after process quiescence, even after an early record cap.
    active(cancelled)?;
    if Instant::now() >= deadline {
        return Err(failed(contract::TIMEOUT));
    }
    let run = run.map_err(|e| {
        failed(format!(
            "{}Error: {}{}",
            contract::LAUNCH_PREFIX,
            e,
            contract::LAUNCH_SUFFIX
        ))
    })?;
    finish(set, limits.max_results as usize, run)
}

fn finish(set: Matches, max_results: usize, run: process::Run) -> Result<SearchResult> {
    if !run.stopped
        && (run.signal.is_some()
            || !run
                .code
                .is_some_and(|c| contract::ACCEPTED_EXITS.contains(&c)))
    {
        let code = run.code.map_or_else(|| "null".into(), |c| c.to_string());
        let signal = run.signal.unwrap_or("null");
        let [start, middle, end] = *contract::EXIT_MESSAGE;
        let mut message = format!("{start}{code}{middle}{signal}{end}");
        let bytes = String::from_utf8_lossy(&run.stderr)
            .encode_utf16()
            .collect::<Vec<_>>();
        let text = js_text::trim(&bytes);
        if !text.is_empty() {
            message.push_str(": ");
            message.push_str(&String::from_utf16_lossy(text));
        }
        return Err(failed(message));
    }
    let mut entries: Vec<_> = set.entries.into_iter().collect();
    entries.sort_unstable_by(|(a, _), (b, _)| depth(a).cmp(&depth(b)).then_with(|| a.cmp(b)));
    let truncated = entries.len() > max_results;
    let matches = entries
        .into_iter()
        .take(max_results)
        .map(|(p, t)| Match {
            f_path: WireText(p),
            f_type: t,
        })
        .collect();
    Ok(SearchResult {
        f_matches: matches,
        f_truncated: truncated,
        f_incomplete: run.stopped || run.code == Some(2),
    })
}

fn depth(text: &[u16]) -> usize {
    text.iter().filter(|&&c| c == 47).count()
}

struct Matches {
    needle: Vec<u16>,
    by_path: bool,
    listed: f64,
    cap: f64,
    entries: HashMap<Vec<u16>, Kind>,
}
impl Matches {
    fn new(query: &[u16], cap: f64) -> Self {
        Self {
            needle: lower(query),
            by_path: query.contains(&47),
            listed: 0.0,
            cap,
            entries: HashMap::new(),
        }
    }
    fn add(&mut self, record: &[u8]) -> bool {
        if self.listed == self.cap {
            return false;
        }
        self.listed += 1.0;
        let text = String::from_utf8_lossy(record);
        let mut p = text.as_ref();
        let mut kind = Kind::V0;
        loop {
            let slash = p.rfind('/');
            let name = if self.by_path {
                p
            } else {
                slash.map_or(p, |i| &p[i + 1..])
            };
            let folded: Vec<_> = name.to_lowercase().encode_utf16().collect();
            if folded.windows(self.needle.len()).any(|s| s == self.needle) {
                self.entries.insert(p.encode_utf16().collect(), kind);
            }
            let Some(i) = slash else { break };
            p = &p[..i];
            kind = Kind::V1;
        }
        true
    }
}

// JS lowercases Unicode runs and keeps individual unpaired surrogate units.
// A query containing one surrogate can match the same unit in a valid pair.
fn lower(units: &[u16]) -> Vec<u16> {
    let mut result = Vec::new();
    let mut word = String::new();
    for c in char::decode_utf16(units.iter().copied()) {
        match c {
            Ok(c) => word.push(c),
            Err(e) => {
                result.extend(word.to_lowercase().encode_utf16());
                word.clear();
                result.push(e.unpaired_surrogate());
            }
        }
    }
    result.extend(word.to_lowercase().encode_utf16());
    result
}

fn exclusion(path: &[u16]) -> OsString {
    let mut units: Vec<_> = "--glob=!".encode_utf16().collect();
    if path.contains(&47) {
        units.push(47);
    }
    for &c in path {
        if matches!(c, 92 | 42 | 63 | 91 | 93 | 123 | 125 | 33) {
            units.push(92);
        }
        units.push(c);
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&units)
    }
    #[cfg(not(windows))]
    {
        String::from_utf16_lossy(&units).into()
    }
}

fn arguments(request: &SearchRequest) -> Vec<OsString> {
    let mut args: Vec<_> = contract::ARGS.iter().map(OsString::from).collect();
    if request.f_includeHidden {
        args.push("--hidden".into());
    }
    if !request.f_respectGitignore {
        args.push("--no-ignore".into());
    }
    args.extend(
        contract::VCS
            .iter()
            .map(|name| exclusion(&name.encode_utf16().collect::<Vec<_>>())),
    );
    args.extend(request.f_excludedPaths.iter().map(|p| exclusion(&p.0)));
    args
}

fn forward_env(key: &OsStr) -> bool {
    let key = key.to_string_lossy();
    let uppercase = key.to_ascii_uppercase();
    !key.to_uppercase().starts_with(contract::PRIVATE_ENV)
        && !contract::SCRUB
            .iter()
            .any(|needle| uppercase.contains(needle))
}
