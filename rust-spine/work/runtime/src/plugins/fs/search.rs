//! `@deepseek-ai/dsh-tool-fs-search` (packages/fs/tool-fs-search): the
//! model-facing `glob` and `grep` tools over the packaged ripgrep binary.
//!
//! Design note (original 841f76d → Rust):
//! - ripgrep runs through `ctx.subprocess` (the shell worker's subprocess
//!   service) with the original's spec: `[rg, --no-config, …argv]`, the
//!   session directory, ignored stdin, capped collection, grace and signal.
//! - Over-cap results are saved by `tools/post-execute` in the original; the
//!   port's tools registry has no such hook (spine ask 20), so the handler
//!   saves through `ctx.spillStore` ([`crate::plugins::spill::spill_store`])
//!   and renders in one step. Without a store the text names no stored file,
//!   exactly as the original without a spill backend.
//! - `timeoutMs` is the cooperative `ToolDefinition.timeoutMs` that the base
//!   bundle's `@deepseek-ai/dsh-tool-call-timeout-policy` enforces. The port's
//!   `ToolDefinition` has no such slot and its registry no `tools/execute`
//!   wrapper, so [`with_deadline`] applies that policy around each call: it
//!   aborts the call's signal after `timeoutMs`, waits for the tool to settle,
//!   and replaces the result with `TOOL_TIMEOUT` only when its own timer fired.
use super::paths;
use super::schema::{checked_arguments, js_trim, ToolFailure};
use super::tool_fs::{ensure_cwd, guidance, object_schema, register};
use crate::leaf_modules::output_retention::{Chunk, ItemRetainer, RetainedItems, TextRetainer, TextRetentionStrategy};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Map, Value};
use crate::plugins::shell::signal::AbortSignal;
use crate::plugins::shell::subprocess::{Collect, SpawnSpec, StdinMode, SubprocessService};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

pub const GLOB_MAX_RESULTS: f64 = 100.0;
pub const GREP_MAX_MATCHES: f64 = 250.0;
pub const GREP_MAX_LINE_BYTES: f64 = 2000.0;
pub const RAW_OUTPUT_MAX_BYTES: f64 = 20_000_000.0;
pub const SEARCH_TIMEOUT_MS: f64 = 30_000.0;
pub const SEARCH_STDERR_MAX_BYTES: f64 = 64.0 * 1024.0;
pub const SEARCH_GRACE_MS: f64 = 3_000.0;
pub const SEARCH_META_MAX_BYTES: f64 = 65_536.0;
/// `MAX_TIMER_DELAY_MS` of dsh-timeout.
pub const MAX_TIMER_DELAY_MS: f64 = 2_147_483_647.0;
pub const GLOB_VCS_EXCLUDES: [&str; 6] = [".git", ".svn", ".hg", ".bzr", ".jj", ".sl"];

// --- configuration (schemastery `Config`) ---

/// `String(data)` as schemastery prints a rejected value.
pub(super) fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| if item.is_null() { String::new() } else { js_string(item) })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
        Value::Number(number) => crate::plugins::fs::schema::js_number(number.as_f64().unwrap_or(f64::NAN)),
        other => other.to_string(),
    }
}

/// Schemastery's `z.object(...)` gate: an absent config is `{}`; any other
/// non-object is rejected as `expected object but got <String(value)>`.
pub(super) fn config_object(config: &Value) -> Result<Value, String> {
    match config {
        Value::Null => Ok(Value::Object(Map::new())),
        Value::Object(_) => Ok(config.clone()),
        other => Err(format!("expected object but got {}", js_string(other))),
    }
}

pub(super) fn config_bool(config: &Value, key: &str, default: Option<bool>) -> Result<Option<bool>, String> {
    match config.get(key) {
        None | Some(Value::Null) => match default {
            Some(value) => Ok(Some(value)),
            None => Ok(None),
        },
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(other) => Err(format!("$.{key} expected boolean but got {}", js_string(other))),
    }
}

pub(super) fn config_number(config: &Value, key: &str, default: f64) -> Result<f64, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        Some(other) => Err(format!("$.{key} expected number but got {}", js_string(other))),
    }
}

/// Resolved `Config`.
#[derive(Clone, Debug)]
pub struct SearchConfig {
    pub sample_over_cap_glob_results: bool,
    pub glob_max_results: f64,
    pub grep_max_matches: f64,
    pub grep_max_line_bytes: f64,
    pub search_meta_max_bytes: f64,
    pub raw_output_max_bytes: f64,
    pub grace_ms: f64,
    pub stderr_max_bytes: f64,
    pub timeout_ms: f64,
}

impl SearchConfig {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let config = &config_object(config)?;
        let sample = match config_bool(config, "sampleOverCapGlobResults", None)? {
            Some(value) => value,
            None => return Err("$.sampleOverCapGlobResults missing required value".into()),
        };
        let resolved = Self {
            sample_over_cap_glob_results: sample,
            glob_max_results: config_number(config, "globMaxResults", GLOB_MAX_RESULTS)?,
            grep_max_matches: config_number(config, "grepMaxMatches", GREP_MAX_MATCHES)?,
            grep_max_line_bytes: config_number(config, "grepMaxLineBytes", GREP_MAX_LINE_BYTES)?,
            search_meta_max_bytes: config_number(config, "searchMetaMaxBytes", SEARCH_META_MAX_BYTES)?,
            raw_output_max_bytes: config_number(config, "rawOutputMaxBytes", RAW_OUTPUT_MAX_BYTES)?,
            grace_ms: config_number(config, "graceMs", SEARCH_GRACE_MS)?,
            stderr_max_bytes: config_number(config, "stderrMaxBytes", SEARCH_STDERR_MAX_BYTES)?,
            timeout_ms: config_number(config, "timeoutMs", SEARCH_TIMEOUT_MS)?,
        };
        let positive = |name: &str, value: f64| -> Result<(), String> {
            if !value.is_finite() || value.fract() != 0.0 || value < 1.0 {
                return Err(format!("tool-fs-search: {name} must be a positive integer"));
            }
            Ok(())
        };
        positive("globMaxResults", resolved.glob_max_results)?;
        positive("grepMaxMatches", resolved.grep_max_matches)?;
        positive("grepMaxLineBytes", resolved.grep_max_line_bytes)?;
        positive("searchMetaMaxBytes", resolved.search_meta_max_bytes)?;
        positive("rawOutputMaxBytes", resolved.raw_output_max_bytes)?;
        positive("graceMs", resolved.grace_ms)?;
        if resolved.grace_ms > MAX_TIMER_DELAY_MS {
            return Err(format!("tool-fs-search: graceMs must be no greater than {}", MAX_TIMER_DELAY_MS as u64));
        }
        positive("stderrMaxBytes", resolved.stderr_max_bytes)?;
        positive("timeoutMs", resolved.timeout_ms)?;
        Ok(resolved)
    }
}

// --- search-core.ts ---

fn search_error(message: String, code: &str) -> ToolFailure {
    ToolFailure::named(message, "SearchError", code)
}

fn aborted_error(tool: &str) -> ToolFailure {
    search_error(
        format!("{tool} was aborted before completion (tool timeout or caller cancellation)"),
        "SEARCH_ABORTED",
    )
}

static RG_OVERRIDE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

/// Tests point the tools at a ripgrep binary of their choice.
#[cfg(test)]
pub(super) fn set_rg_path(path: Option<PathBuf>) {
    *RG_OVERRIDE.get_or_init(|| Mutex::new(None)).lock().unwrap() = path;
}

/// `resolveRgPath()` of dsh-util-ripgrep, resolved once per process. The
/// first existing file of [`rg_candidates`] for the running executable; in
/// debug and test builds, then the product's own pinned ripgrep package
/// (`node_modules/.dsh-ripgrep`, prepared by tools/ripgrep-resources.mjs) at
/// the location fixed when this crate was built. No system executable, cwd or
/// ancestor search is used.
pub fn resolve_rg_path() -> Option<PathBuf> {
    if let Some(path) = RG_OVERRIDE.get_or_init(|| Mutex::new(None)).lock().unwrap().clone() {
        return Some(path);
    }
    static RESOLVED: OnceLock<Option<PathBuf>> = OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            let exe = std::env::current_exe().ok();
            let installed = exe
                .iter()
                .flat_map(|exe| rg_candidates(exe, cfg!(windows)))
                .find(|path| path.is_file());
            if installed.is_some() || !cfg!(debug_assertions) {
                return installed;
            }
            let packaged = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../node_modules/.dsh-ripgrep/bin")
                .join(if cfg!(windows) { "rg.exe" } else { "rg" });
            packaged.is_file().then_some(packaged)
        })
        .clone()
}

/// Installed locations of the packaged ripgrep for one running executable,
/// in lookup order:
/// 1. the `<exe>-rg` sidecar (`<stem>-rg.exe` on Windows);
/// 2. the desktop bundle's resource `ripgrep/bin/rg[.exe]`
///    (desktop/tauri.windows.conf.json maps `node_modules/.dsh-ripgrep` to
///    `ripgrep`), beside the desktop executable (the Windows resource
///    directory is the executable's directory);
/// 3. only for an executable in `runtime/cli/bin` (the bundled CLI, which
///    the bundle installs at `runtime/cli/bin/dsh.exe`, see
///    tools/prepare-windows-cli.mjs): the same resource at the bundle root;
/// 4. only for an executable in `Contents/MacOS` (macOS app bundles):
///    `Contents/Resources/ripgrep/bin/rg`.
pub(super) fn rg_candidates(exe: &Path, windows: bool) -> Vec<PathBuf> {
    let binary = if windows { "rg.exe" } else { "rg" };
    let mut candidates = Vec::new();
    let sidecar = if windows {
        exe.file_stem().map(|stem| exe.with_file_name(format!("{}-rg.exe", stem.to_string_lossy())))
    } else {
        exe.file_name().map(|name| exe.with_file_name(format!("{}-rg", name.to_string_lossy())))
    };
    candidates.extend(sidecar);
    if let Some(dir) = exe.parent() {
        let resource = |root: &Path| root.join("ripgrep").join("bin").join(binary);
        candidates.push(resource(dir));
        // Each layout fallback applies only to its own installed layout, so an
        // unrelated executable never reaches a ripgrep outside the product.
        if dir.ends_with("runtime/cli/bin") {
            if let Some(root) = dir.parent().and_then(Path::parent).and_then(Path::parent) {
                candidates.push(resource(root));
            }
        }
        if !windows && dir.ends_with("Contents/MacOS") {
            if let Some(contents) = dir.parent() {
                candidates.push(resource(&contents.join("Resources")));
            }
        }
    }
    candidates
}

/// `RipgrepRun`.
pub struct RipgrepRun {
    pub stdout: String,
    pub no_matches: bool,
    pub workdir: String,
}

fn stderr_excerpt(text: &str, truncated: bool) -> String {
    let text = js_trim(text);
    if text.is_empty() {
        return String::new();
    }
    if truncated {
        format!("{text} [stderr truncated]")
    } else {
        text.to_owned()
    }
}

/// `classifyRunFailure`.
fn classify_run_failure(tool: &str, exit: i64, stderr: &str, truncated: bool) -> ToolFailure {
    let stderr = stderr_excerpt(stderr, truncated);
    let lowered = stderr.to_lowercase();
    if lowered.contains("regex parse error") || lowered.contains("error parsing glob") {
        return search_error(format!("{tool} pattern rejected by ripgrep: {stderr}"), "SEARCH_INVALID_PATTERN");
    }
    let suffix = if stderr.is_empty() { String::new() } else { format!(": {stderr}") };
    search_error(format!("{tool} search failed (exit {exit}){suffix}"), "SEARCH_FAILED")
}

/// `runRipgrep(ctx, exec, toolName, argv, rawOutputMaxBytes, graceMs, stderrMaxBytes)`.
pub async fn run_ripgrep(
    ctx: &Context,
    call: &ToolInvocation,
    tool: &str,
    argv: &[String],
    raw_output_max_bytes: f64,
    grace_ms: f64,
    stderr_max_bytes: f64,
) -> Result<RipgrepRun, ToolFailure> {
    let is_aborted = || *call.signal.borrow();
    if is_aborted() {
        return Err(aborted_error(tool));
    }
    let workdir = ensure_cwd(ctx, call).await?;
    let launch_failed =
        || search_error(format!("{tool} could not start its search command (ripgrep launch failed)"), "SEARCH_FAILED");
    // `spawnRipgrep(ctx.subprocess, spec)`: resolution or synchronous spawn failures.
    let spawned = match (ctx.get::<SubprocessService>("subprocess"), resolve_rg_path()) {
        (Some(subprocess), Some(executable)) => {
            let mut full = vec![executable.to_string_lossy().into_owned(), "--no-config".to_owned()];
            full.extend(argv.iter().cloned());
            subprocess
                .0
                .spawn(SpawnSpec {
                    argv: full,
                    cwd: workdir.clone(),
                    stdin: StdinMode::Ignore,
                    stdout: Collect { max_bytes: raw_output_max_bytes as u64, spill_max_bytes: None },
                    stderr: Collect { max_bytes: stderr_max_bytes as u64, spill_max_bytes: None },
                    grace_ms,
                    signal: Some(AbortSignal::from_registry(&call.signal, "AbortError: This operation was aborted")),
                    env: Vec::new(),
                })
                .map_err(|_| ())
        }
        _ => Err(()),
    };
    let handle = match spawned {
        Ok(handle) => handle,
        Err(()) if is_aborted() => return Err(aborted_error(tool)),
        Err(()) => return Err(launch_failed()),
    };
    let outcome = handle.done().await.map_err(|_| {
        search_error(
            format!("{tool} subprocess failed before reporting an outcome (ripgrep provider failure)"),
            "SEARCH_FAILED",
        )
    })?;
    let stdout = handle.stdout.read_from(0);
    let stderr = handle.stderr.read_from(0);
    if is_aborted() {
        return Err(aborted_error(tool));
    }
    let code = match (&outcome.signal, outcome.exit_code) {
        (None, Some(code)) => i64::from(code),
        (signal, _) => {
            return Err(search_error(
                format!(
                    "{tool} search command was killed by signal {}",
                    signal.as_deref().unwrap_or("(unknown)")
                ),
                "SEARCH_FAILED",
            ))
        }
    };
    if code != 0 && code != 1 {
        return Err(classify_run_failure(tool, code, &stderr.text, stderr.lossy));
    }
    // `completeStdout(toolName, stdout, rawOutputMaxBytes)`.
    let narrow = "narrow pattern, path, or include and retry";
    if stdout.lossy {
        return Err(search_error(
            format!("{tool} produced more raw output than the subprocess seam retained within the {}-byte cap; {narrow}", js_num(raw_output_max_bytes)),
            "SEARCH_RAW_OUTPUT_OVERFLOW",
        ));
    }
    if stdout.text.len() as f64 > raw_output_max_bytes {
        return Err(search_error(
            format!(
                "{tool} produced {} bytes of raw output, over the {}-byte cap; {narrow}",
                stdout.text.len(),
                js_num(raw_output_max_bytes)
            ),
            "SEARCH_RAW_OUTPUT_OVERFLOW",
        ));
    }
    Ok(RipgrepRun {
        stdout: stdout.text,
        no_matches: code == 1,
        workdir,
    })
}

/// `toWorkdirRelative(path, workdir)`.
pub fn to_workdir_relative(path: &str, workdir: &str) -> String {
    if !paths::is_absolute(path) {
        return path.to_owned();
    }
    let rel = paths::relative(workdir, path);
    if rel.is_empty() {
        return ".".into();
    }
    if rel == ".." || rel.starts_with(&format!("..{}", paths::sep())) {
        return path.to_owned();
    }
    rel
}

/// `GrepMatch`.
#[derive(Clone, Debug, PartialEq)]
pub struct GrepMatch {
    pub path: String,
    pub line_number: f64,
    pub line: String,
}

/// `previewLine(line, maxBytes)`.
pub fn preview_line(line: &str, max_bytes: f64) -> String {
    let mut retainer = TextRetainer::new(TextRetentionStrategy::Head { max_bytes }).expect("validated budget");
    retainer.push(Chunk::Bytes(line.as_bytes().to_vec())).expect("byte chunk");
    let kept = retainer.finish().expect("byte chunks");
    let text = String::from_utf16_lossy(&kept.text);
    if kept.truncated {
        format!("{text} (line truncated)")
    } else {
        text
    }
}

fn retain_grep_matches(matches: &[GrepMatch], max_matches: f64, max_line_bytes: f64) -> RetainedItems<GrepMatch> {
    let mut retainer = ItemRetainer::new(max_matches).expect("validated budget");
    for m in matches {
        retainer.push(GrepMatch {
            line: preview_line(&m.line, max_line_bytes),
            ..m.clone()
        });
    }
    retainer.finish()
}

/// `SpillRef` of dsh-spill.
pub use crate::plugins::spill::SpillRef;

/// `trySaveFormattedResult(ctx, exec, suggestedName, content)`: best-effort
/// save of the complete formatted result through `ctx.spillStore`; a missing
/// backend or a `saveText` rejection logs a warning and returns `None`.
async fn try_save_formatted_result(ctx: &Context, call: &ToolInvocation, suggested: &str, content: &str) -> Option<SpillRef> {
    use crate::plugins::spill::{spill_store, SaveTextSpill, SpillOwner, SpillSource};
    let session_id = call.agent.id();
    let Some(store) = spill_store(ctx) else {
        ctx.warn(format!(
            "tool-fs-search: no ctx.spillStore backend loaded; complete {} result not saved",
            call.name
        ));
        return None;
    };
    let save = SaveTextSpill {
        owner: SpillOwner { session_id },
        source: SpillSource::Tool {
            tool_name: call.name.clone(),
            call_id: call.call_id.clone(),
            label: "result".into(),
        },
        suggested_name: suggested.to_owned(),
        content: content.to_owned(),
    };
    match store.save_text(save).await {
        Ok(spill) => Some(spill),
        Err(error) => {
            ctx.warn(format!(
                "tool-fs-search: saveText failed for {}: {error}; complete result not saved",
                call.name
            ));
            None
        }
    }
}

// --- presentation.ts ---

fn meta_bytes(meta: &Value) -> usize {
    serde_json::to_string(meta).map_or(0, |text| text.len())
}

fn cap_meta_bytes(mut meta: Value, key: &str, max: f64) -> Value {
    meta = crate::plugins::fs::schema::js_json(meta);
    if meta_bytes(&meta) as f64 <= max {
        return meta;
    }
    meta["truncated"] = json!(true);
    loop {
        let len = meta[key].as_array().map_or(0, Vec::len);
        if len <= 1 || meta_bytes(&meta) as f64 <= max {
            break;
        }
        meta[key].as_array_mut().expect("array").pop();
    }
    meta
}

/// `grepSearchMeta(retained, maxMetaBytes)`.
fn grep_search_meta(retained: &RetainedItems<GrepMatch>, max: f64) -> Value {
    let mut files: Vec<(String, Vec<Value>)> = Vec::new();
    for m in &retained.items {
        let entry = json!({"lineNumber": m.line_number, "line": m.line});
        match files.iter_mut().find(|(path, _)| *path == m.path) {
            Some((_, group)) => group.push(entry),
            None => files.push((m.path.clone(), vec![entry])),
        }
    }
    let files: Vec<Value> = files
        .into_iter()
        .map(|(path, matches)| json!({"path": path, "matches": matches}))
        .collect();
    cap_meta_bytes(
        json!({"shape": "matches", "files": files, "truncated": retained.truncated, "total": retained.seen}),
        "files",
        max,
    )
}

/// `globSearchMeta(retained, maxMetaBytes)`.
fn glob_search_meta(items: &[String], truncated: bool, seen: usize, max: f64) -> Value {
    cap_meta_bytes(
        json!({"shape": "paths", "paths": items, "truncated": truncated, "total": seen}),
        "paths",
        max,
    )
}

// --- glob.ts ---

/// `GlobInput`.
#[derive(Clone, Debug)]
pub struct GlobInput {
    pub pattern: String,
    pub path: Option<String>,
}

/// `parseGlobArgs(args)`.
pub fn parse_glob_args(args: &Value) -> Result<GlobInput, ToolFailure> {
    let pattern = args["pattern"].as_str().unwrap_or_default();
    if js_trim(pattern).is_empty() {
        return Err(ToolFailure::arg("pattern must be a non-empty string"));
    }
    let path = args.get("path").and_then(Value::as_str);
    if path.is_some_and(|path| js_trim(path).is_empty()) {
        return Err(ToolFailure::arg("path must be a non-empty string when given"));
    }
    Ok(GlobInput {
        pattern: pattern.to_owned(),
        path: path.map(str::to_owned),
    })
}

/// `/^[\w .-]+$/`.
fn plain_directory(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == ' ' || c == '.' || c == '-')
}

/// `buildGlobCommand(input)`.
pub fn build_glob_command(input: &GlobInput) -> Vec<String> {
    let segments: Vec<&str> = input.pattern.split('/').collect();
    let directories = &segments[..segments.len() - 1];
    let mut pruning: Vec<String> = Vec::new();
    if input.path.is_none()
        && !directories.is_empty()
        && directories
            .iter()
            .all(|part| plain_directory(part) && *part != "." && *part != ".." && !GLOB_VCS_EXCLUDES.contains(part))
    {
        let mut unique: Vec<&str> = Vec::new();
        for part in directories {
            if !unique.contains(part) {
                unique.push(part);
            }
        }
        let directory_glob = format!("--glob={{{}}}/", unique.join(","));
        // `.length` counts UTF-16 units; the accepted parts are ASCII.
        if directory_glob.len() + "--glob=!**".len() + 2 <= 8 * 1024 {
            pruning.push("--glob=!**".into());
            pruning.push(directory_glob);
        }
    }
    let mut parts = vec!["--files".to_owned()];
    parts.extend(pruning);
    parts.push(format!("--glob={}", input.pattern));
    parts.push("--sort=modified".into());
    parts.push("--no-ignore".into());
    parts.push("--hidden".into());
    for name in GLOB_VCS_EXCLUDES {
        parts.push(format!("--glob=!**/{name}"));
        parts.push(format!("--glob=!**/{name}/**"));
    }
    if let Some(path) = &input.path {
        parts.push("--".into());
        parts.push(path.clone());
    }
    parts
}

/// `GlobSample`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobSample {
    pub items: Vec<String>,
    pub shown: usize,
    pub total: usize,
}

fn strip_leading_separators(path: &str) -> &str {
    path.trim_start_matches(paths::sep())
}

fn relative_to_search_root<'a>(path: &'a str, root: &str) -> &'a str {
    let sep = paths::sep();
    if root == "." {
        return path.strip_prefix(&format!(".{sep}")).unwrap_or(path);
    }
    let trimmed = root.trim_end_matches(sep);
    if trimmed.is_empty() {
        return strip_leading_separators(path);
    }
    if path == trimmed {
        return "";
    }
    path.strip_prefix(&format!("{trimmed}{sep}")).unwrap_or(path)
}

fn top_level_segment(path: &str) -> &str {
    let trimmed = strip_leading_separators(path);
    match trimmed.find(paths::sep()) {
        Some(cut) => &trimmed[..cut],
        None => trimmed,
    }
}

/// `sampleAcrossTopLevel(paths, maxItems, root)`.
pub fn sample_across_top_level(all: &[String], max_items: usize, root: &str) -> GlobSample {
    // Groups in first-seen order, found through a map (`Map<string, string[]>`).
    let mut order: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (index, path) in all.iter().enumerate() {
        let key = top_level_segment(relative_to_search_root(path, root));
        let slot = *order.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[slot].push(index);
    }
    // Round-robin; the first round visits groups in order, so taking by group
    // index keeps the original's first-taken order.
    let mut taken: Vec<Vec<usize>> = vec![Vec::new(); groups.len()];
    let mut active: Vec<(usize, usize)> = (0..groups.len()).map(|g| (g, 0)).collect();
    let mut count = 0;
    while !active.is_empty() && count < max_items {
        let mut next = Vec::new();
        for (group, index) in active {
            if count >= max_items {
                break;
            }
            count += 1;
            taken[group].push(groups[group][index]);
            if index + 1 < groups[group].len() {
                next.push((group, index + 1));
            }
        }
        active = next;
    }
    let shown = taken.iter().filter(|bucket| !bucket.is_empty()).count();
    GlobSample {
        items: taken.iter().flat_map(|bucket| bucket.iter().map(|&i| all[i].clone())).collect(),
        shown,
        total: groups.len(),
    }
}

fn format_glob_page(items: &[String], seen: usize, spill: Option<&SpillRef>, basis: &str) -> String {
    let recovery = match spill {
        Some(spill) => format!("Full sorted result stored at: {}. {}", spill.locator, spill.retrieval_hint),
        None => "The complete result could not be saved; narrow pattern or path to see more.".into(),
    };
    format!("{}\n\n(Showing {} of {seen} paths{basis} {recovery})", items.join("\n"), items.len())
}

/// `formatGlobOutput(sample, seen, spillRef)`.
pub fn format_glob_output(sample: &GlobSample, seen: usize, spill: Option<&SpillRef>) -> String {
    let basis = if sample.total == seen {
        ".".to_owned()
    } else {
        format!(
            ", sampled across {} of the {} top-level entries this pattern matched instead of taken in modification-time order.{}",
            sample.shown,
            sample.total,
            if sample.shown < sample.total { " Narrow path to inspect a specific subtree." } else { "" }
        )
    };
    format_glob_page(&sample.items, seen, spill, &basis)
}

fn render_glob_paths(all: &[String], config: &SearchConfig, root: &str, spill: Option<&SpillRef>) -> String {
    if all.is_empty() {
        return "No files found".into();
    }
    let max = config.glob_max_results as usize;
    if all.len() <= max {
        return all.join("\n");
    }
    if !config.sample_over_cap_glob_results {
        return format_glob_page(&all[..max], all.len(), spill, ".");
    }
    format_glob_output(&sample_across_top_level(all, max, root), all.len(), spill)
}

fn glob_card_page(all: &[String], config: &SearchConfig, root: &str) -> (Vec<String>, bool) {
    let max = config.glob_max_results as usize;
    if all.len() <= max {
        return (all.to_vec(), false);
    }
    if !config.sample_over_cap_glob_results {
        return (all[..max].to_vec(), true);
    }
    (sample_across_top_level(all, max, root).items, true)
}

fn text_outcome(text: String, meta: Value) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": text})],
        is_error: false,
        meta: Some(crate::plugins::fs::schema::js_json(meta)),
        ..ToolOutcome::default()
    }
}

struct GlobTool {
    ctx: Context,
    config: SearchConfig,
    parameters: Value,
}

impl GlobTool {
    async fn run(&self, call: &ToolInvocation) -> Result<Searched, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let input = parse_glob_args(&args)?;
        let c = &self.config;
        let run = run_ripgrep(
            &self.ctx,
            call,
            "glob",
            &build_glob_command(&input),
            c.raw_output_max_bytes,
            c.grace_ms,
            c.stderr_max_bytes,
        )
        .await?;
        let root = match &input.path {
            None => ".".to_owned(),
            Some(path) => to_workdir_relative(path, &run.workdir),
        };
        let all: Vec<String> = if run.no_matches {
            Vec::new()
        } else {
            run.stdout
                .split('\n')
                .filter(|line| !line.is_empty())
                .map(|line| to_workdir_relative(line, &run.workdir))
                .collect()
        };
        let (items, truncated) = glob_card_page(&all, c, &root);
        let outcome = text_outcome(
            render_glob_paths(&all, c, &root, None),
            glob_search_meta(&items, truncated, all.len(), c.search_meta_max_bytes),
        );
        if all.len() <= c.glob_max_results as usize {
            return Ok(Searched { outcome, spill: None });
        }
        let content = all.join("\n");
        let config = c.clone();
        Ok(Searched {
            outcome,
            spill: Some(PendingSpill {
                suggested_name: "glob-results.txt",
                content,
                render: Box::new(move |spill| render_glob_paths(&all, &config, &root, spill)),
            }),
        })
    }
}

// --- grep.ts ---

/// `GrepInput`.
#[derive(Clone, Debug)]
pub struct GrepInput {
    pub pattern: String,
    pub path: Option<String>,
    pub include: Option<String>,
}

fn validate_include(include: &str) -> Result<(), ToolFailure> {
    if js_trim(include).is_empty() {
        return Err(ToolFailure::arg("include must be a non-empty glob when given"));
    }
    if include.starts_with('!') {
        return Err(ToolFailure::arg(
            "include must be a positive glob filter; negated patterns (\"!…\") are not supported",
        ));
    }
    let mut depth = 0usize;
    for c in include.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                return Err(ToolFailure::arg(
                    "include must be one glob, not a comma-separated list (use {a,b} alternation instead)",
                ))
            }
            _ => {}
        }
    }
    Ok(())
}

/// `parseGrepArgs(args)`.
pub fn parse_grep_args(args: &Value) -> Result<GrepInput, ToolFailure> {
    let pattern = args["pattern"].as_str().unwrap_or_default();
    if pattern.is_empty() {
        return Err(ToolFailure::arg("pattern must be a non-empty string"));
    }
    let path = args.get("path").and_then(Value::as_str);
    if path.is_some_and(|path| js_trim(path).is_empty()) {
        return Err(ToolFailure::arg("path must be a non-empty string when given"));
    }
    let include = args.get("include").and_then(Value::as_str).filter(|include| !include.is_empty());
    if let Some(include) = include {
        validate_include(include)?;
    }
    Ok(GrepInput {
        pattern: pattern.to_owned(),
        path: path.map(str::to_owned),
        include: include.map(str::to_owned),
    })
}

/// `buildGrepCommand(input)`.
pub fn build_grep_command(input: &GrepInput) -> Vec<String> {
    let mut parts = vec!["--json".to_owned(), format!("--regexp={}", input.pattern)];
    if let Some(include) = &input.include {
        parts.push(format!("--glob={include}"));
    }
    if let Some(path) = &input.path {
        parts.push("--".into());
        parts.push(path.clone());
    }
    parts
}

fn malformed(detail: &str) -> ToolFailure {
    search_error(format!("grep received malformed ripgrep --json output ({detail})"), "SEARCH_FAILED")
}

fn parse_record(line: &str) -> Result<Option<GrepMatch>, ToolFailure> {
    let parsed: Value = serde_json::from_str(line).map_err(|_| malformed("a line is not JSON"))?;
    if !parsed.is_object() {
        return Err(malformed("a record is not an object"));
    }
    if parsed.get("type").and_then(Value::as_str) != Some("match") {
        return Ok(None);
    }
    let data = match parsed.get("data") {
        Some(data @ Value::Object(_)) => data,
        _ => return Err(malformed("a match record has no data")),
    };
    let path = data
        .get("path")
        .filter(|p| p.is_object())
        .and_then(|p| p.get("text"))
        .and_then(Value::as_str)
        .ok_or_else(|| malformed("a match record has no path text"))?;
    let line_number = data
        .get("line_number")
        .and_then(Value::as_f64)
        .ok_or_else(|| malformed("a match record has no line number"))?;
    let lines = match data.get("lines") {
        Some(lines @ Value::Object(_)) => lines,
        _ => return Err(malformed("a match record has no line content")),
    };
    if let Some(text) = lines.get("text").and_then(Value::as_str) {
        let text = text.strip_suffix('\n').map(|t| t.strip_suffix('\r').unwrap_or(t)).unwrap_or(text);
        return Ok(Some(GrepMatch {
            path: path.to_owned(),
            line_number,
            line: text.to_owned(),
        }));
    }
    if lines.get("bytes").and_then(Value::as_str).is_some() {
        return Ok(Some(GrepMatch {
            path: path.to_owned(),
            line_number,
            line: "(line is not valid UTF-8)".into(),
        }));
    }
    Err(malformed("a match record has neither line text nor bytes"))
}

/// `parseGrepMatches(stdout)`.
pub fn parse_grep_matches(stdout: &str) -> Result<Vec<GrepMatch>, ToolFailure> {
    let mut matches = Vec::new();
    for line in stdout.split('\n').filter(|line| !line.is_empty()) {
        if let Some(found) = parse_record(line)? {
            matches.push(found);
        }
    }
    Ok(matches)
}

fn match_noun(count: f64) -> &'static str {
    if count == 1.0 {
        "match"
    } else {
        "matches"
    }
}

fn js_num(n: f64) -> String {
    super::schema::js_number(n)
}

/// `formatGrepMatches(matches)`.
pub fn format_grep_matches(matches: &[GrepMatch]) -> String {
    let mut order: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut groups: Vec<(&str, Vec<&GrepMatch>)> = Vec::new();
    for m in matches {
        let slot = *order.entry(m.path.as_str()).or_insert_with(|| {
            groups.push((&m.path, Vec::new()));
            groups.len() - 1
        });
        groups[slot].1.push(m);
    }
    groups
        .iter()
        .map(|(path, group)| {
            let lines: Vec<String> = group
                .iter()
                .map(|m| format!("Line {}: {}", js_num(m.line_number), m.line))
                .collect();
            format!("{path}\n{}", lines.join("\n"))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// `formatGrepOutput(retained, spillRef)`.
pub fn format_grep_output(retained: &RetainedItems<GrepMatch>, spill: Option<&SpillRef>) -> String {
    let header = if retained.truncated {
        format!("Found {} of {} matches", js_num(retained.kept), js_num(retained.seen))
    } else {
        format!("Found {} {}", js_num(retained.seen), match_noun(retained.seen))
    };
    let body = format_grep_matches(&retained.items);
    if !retained.truncated {
        return format!("{header}\n\n{body}");
    }
    let recovery = match spill {
        Some(spill) => format!("Full grep result stored at: {}. {}", spill.locator, spill.retrieval_hint),
        None => "The complete result could not be saved; narrow pattern, path, or include to see more.".into(),
    };
    format!("{header}\n\n{body}\n\n({recovery})")
}

fn format_retained_grep(retained: &RetainedItems<GrepMatch>, spill: Option<&SpillRef>) -> String {
    if retained.seen == 0.0 {
        return "No matches found".into();
    }
    format_grep_output(retained, spill)
}

struct GrepTool {
    ctx: Context,
    config: SearchConfig,
    parameters: Value,
}

impl GrepTool {
    async fn run(&self, call: &ToolInvocation) -> Result<Searched, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let input = parse_grep_args(&args)?;
        let c = &self.config;
        let run = run_ripgrep(
            &self.ctx,
            call,
            "grep",
            &build_grep_command(&input),
            c.raw_output_max_bytes,
            c.grace_ms,
            c.stderr_max_bytes,
        )
        .await?;
        let matches: Vec<GrepMatch> = if run.no_matches {
            Vec::new()
        } else {
            parse_grep_matches(&run.stdout)?
                .into_iter()
                .map(|m| GrepMatch {
                    path: to_workdir_relative(&m.path, &run.workdir),
                    ..m
                })
                .collect()
        };
        let retained = retain_grep_matches(&matches, c.grep_max_matches, c.grep_max_line_bytes);
        let outcome = text_outcome(
            format_retained_grep(&retained, None),
            grep_search_meta(&retained, c.search_meta_max_bytes),
        );
        if matches.len() as f64 <= c.grep_max_matches {
            return Ok(Searched { outcome, spill: None });
        }
        // The spill artifact holds the COMPLETE result: preview each line, but
        // keep every match (no inline cap).
        let previewed: Vec<GrepMatch> = matches
            .iter()
            .map(|m| GrepMatch {
                line: preview_line(&m.line, c.grep_max_line_bytes),
                ..m.clone()
            })
            .collect();
        let count = matches.len() as f64;
        Ok(Searched {
            outcome,
            spill: Some(PendingSpill {
                suggested_name: "grep-results.txt",
                content: format!("Found {} {}\n\n{}", js_num(count), match_noun(count), format_grep_matches(&previewed)),
                render: Box::new(move |spill| format_retained_grep(&retained, spill)),
            }),
        })
    }
}

/// `TOOL_TIMEOUT` of dsh-tool-call-timeout-policy.
pub const TOOL_TIMEOUT: &str = "TOOL_TIMEOUT";

/// dsh-tool-call-timeout-policy's `tools/execute` wrapper for a definition
/// declaring `timeoutMs`: dispatch with a signal derived from the caller's
/// and a `timeoutMs` deadline, await the tool, and substitute
/// `toolTimeoutResult(timeoutMs)` when the deadline (not the caller) fired.
pub async fn with_deadline<T, F, Fut>(call: ToolInvocation, timeout_ms: f64, run: F) -> Result<T, ToolOutcome>
where
    F: FnOnce(ToolInvocation) -> Fut,
    Fut: std::future::Future<Output = T>,
{
    use std::sync::atomic::{AtomicBool, Ordering};
    // `deadline(upstream, timeoutMs, code)`: `<= 0` arms no timer; a budget
    // outside the timer range is refused before dispatch (`assertTimerDelay`).
    if timeout_ms <= 0.0 {
        return Ok(run(call).await);
    }
    if !timeout_ms.is_finite() || timeout_ms > MAX_TIMER_DELAY_MS {
        return Err(ToolFailure::plain(format!(
            "deadline timeoutMs must be a positive finite number no greater than {}",
            js_num(MAX_TIMER_DELAY_MS)
        ))
        .outcome());
    }
    let mut upstream = call.signal.clone();
    let (sender, derived) = tokio::sync::watch::channel(*upstream.borrow());
    let fired = Arc::new(AtomicBool::new(false));
    let timer_fired = fired.clone();
    let watcher = tokio::spawn(async move {
        let caller = async {
            if upstream.wait_for(|aborted| *aborted).await.is_err() {
                std::future::pending::<()>().await;
            }
        };
        tokio::select! {
            _ = caller => { let _ = sender.send(true); }
            _ = tokio::time::sleep(Duration::from_secs_f64(timeout_ms / 1000.0)) => {
                timer_fired.store(true, Ordering::SeqCst);
                let _ = sender.send(true);
            }
        }
        // Keep the derived signal alive (unaborted) until the call settles.
        std::future::pending::<()>().await;
    });
    let outcome = run(ToolInvocation { signal: derived, ..call }).await;
    watcher.abort();
    if fired.load(Ordering::SeqCst) {
        let message = format!("tool call timed out after {}ms", js_num(timeout_ms));
        return Err(ToolFailure::named(message, "ToolTimeoutError", TOOL_TIMEOUT).outcome());
    }
    Ok(outcome)
}

/// A successful search: its rendered outcome without a saved result, and the
/// complete over-cap result still to be saved.
struct Searched {
    outcome: ToolOutcome,
    spill: Option<PendingSpill>,
}

/// The post-execute spill of one over-cap result: what to save, and how the
/// model-facing text renders with the saved reference (or without one).
struct PendingSpill {
    suggested_name: &'static str,
    content: String,
    render: Box<dyn FnOnce(Option<&SpillRef>) -> String + Send>,
}

/// One search call: dispatch under the deadline; then, as the original's
/// `tools/post-execute` listener does for an accepted, direct, successful
/// call, save the complete over-cap result outside the deadline and replace
/// the content with the recovery text. A failed or timed-out call saves nothing.
async fn settle_search<Fut>(ctx: Context, call: ToolInvocation, timeout_ms: f64, run: impl FnOnce(ToolInvocation) -> Fut) -> ToolOutcome
where
    Fut: std::future::Future<Output = Result<Searched, ToolFailure>>,
{
    // `post-execute` sees the caller's identity and signal, not the deadline's.
    let identity = ToolInvocation {
        agent: call.agent.clone(),
        turn: call.turn,
        step: call.step,
        call_id: call.call_id.clone(),
        name: call.name.clone(),
        arguments: call.arguments.clone(),
        call_seq: call.call_seq,
        signal: call.signal.clone(),
    };
    let searched = match with_deadline(call, timeout_ms, run).await {
        Err(timeout) => return timeout,
        Ok(Err(failure)) => return failure.outcome(),
        Ok(Ok(searched)) => searched,
    };
    let Some(pending) = searched.spill else {
        return searched.outcome;
    };
    let saved = try_save_formatted_result(&ctx, &identity, pending.suggested_name, &pending.content).await;
    ToolOutcome {
        content: vec![json!({"type": "text", "text": (pending.render)(saved.as_ref())})],
        ..searched.outcome
    }
}

struct Handler<T>(Arc<T>);

impl ToolHandler for Handler<GlobTool> {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("glob")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        let timeout_ms = tool.config.timeout_ms;
        Box::pin(settle_search(tool.ctx.clone(), call, timeout_ms, move |call| async move { tool.run(&call).await }))
    }
}

impl ToolHandler for Handler<GrepTool> {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("grep")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        let timeout_ms = tool.config.timeout_ms;
        Box::pin(settle_search(tool.ctx.clone(), call, timeout_ms, move |call| async move { tool.run(&call).await }))
    }
}

/// `apply(ctx, config)`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let config = SearchConfig::parse(&config)?;

    let over_cap = if config.sample_over_cap_glob_results {
        "is sampled across top-level entries"
    } else {
        "keeps the first paths"
    };
    let mut properties = Map::new();
    properties.insert(
        "pattern".into(),
        json!({"type": "string", "description": "Glob pattern to match file paths against (e.g. \"**/*.ts\", \"src/**/*.test.js\"). A pattern with no \"/\" matches the basename at any depth, so \"*\" and \"*.ts\" both search the whole tree; include a separator to anchor the depth."}),
    );
    properties.insert(
        "path".into(),
        json!({"type": "string", "description": "Directory to search in. Defaults to the session workspace; a relative path resolves against it."}),
    );
    let parameters = object_schema(properties, &["pattern"]);
    register(
        ctx,
        ToolDefinition {
            name: "glob".into(),
            description: format!(
                "Find files, not directories, whose paths match a glob pattern, including hidden and ignored files. Returns up to {} paths in modification-time order; a larger result {over_cap} and reports where the complete list was saved.",
                js_num(config.glob_max_results)
            ),
            parameters: parameters.clone(),
            defer_loading: false,
        },
        Arc::new(Handler(Arc::new(GlobTool {
            ctx: ctx.clone(),
            config: config.clone(),
            parameters,
        }))),
    )?;
    guidance(
        ctx,
        "glob",
        "TOOL_GLOB",
        "Use the glob tool — not shell find — to discover files by path pattern.".into(),
    )?;

    let mut properties = Map::new();
    properties.insert(
        "pattern".into(),
        json!({"type": "string", "description": "Regular expression to search for (ripgrep syntax)."}),
    );
    properties.insert(
        "path".into(),
        json!({"type": "string", "description": "File or directory to search. Defaults to the session workspace; a relative path resolves against it."}),
    );
    properties.insert(
        "include".into(),
        json!({"type": "string", "description": "One glob filter for which files to search (e.g. \"*.ts\", \"*.{js,jsx}\"). Not a list; negation is not supported."}),
    );
    let parameters = object_schema(properties, &["pattern"]);
    register(
        ctx,
        ToolDefinition {
            name: "grep".into(),
            description: format!(
                "Search file contents with a ripgrep regular expression. Returns matching lines with line numbers, grouped by file. Returns up to {} matches; a larger result reports where the complete match list was saved.",
                js_num(config.grep_max_matches)
            ),
            parameters: parameters.clone(),
            defer_loading: false,
        },
        Arc::new(Handler(Arc::new(GrepTool {
            ctx: ctx.clone(),
            config,
            parameters,
        }))),
    )?;
    guidance(
        ctx,
        "grep",
        "TOOL_GREP",
        "Use the grep tool — not shell grep or rg — to search file contents. Use read on a matched file when you need surrounding context.".into(),
    )
}

#[cfg(test)]
mod rg_tests {
    use super::*;

    #[test]
    fn installed_ripgrep_locations() {
        let windows = rg_candidates(Path::new("C:/Program Files/DSH/runtime/cli/bin/dsh.exe"), true);
        assert_eq!(windows, [
            PathBuf::from("C:/Program Files/DSH/runtime/cli/bin/dsh-rg.exe"),
            PathBuf::from("C:/Program Files/DSH/runtime/cli/bin/ripgrep/bin/rg.exe"),
            PathBuf::from("C:/Program Files/DSH/ripgrep/bin/rg.exe"),
        ]);
        let desktop = rg_candidates(Path::new("C:/Program Files/DSH/DSH.exe"), true);
        assert_eq!(desktop[1], PathBuf::from("C:/Program Files/DSH/ripgrep/bin/rg.exe"));
        assert_eq!(desktop.len(), 2);
        // A desktop executable installed deeper never climbs to an ancestor's ripgrep.
        let deep = rg_candidates(Path::new("C:/Users/u/AppData/Local/DSH/DSH.exe"), true);
        assert_eq!(deep, [
            PathBuf::from("C:/Users/u/AppData/Local/DSH/DSH-rg.exe"),
            PathBuf::from("C:/Users/u/AppData/Local/DSH/ripgrep/bin/rg.exe"),
        ]);
        let mac = rg_candidates(Path::new("/Applications/DSH.app/Contents/MacOS/dsh"), false);
        assert_eq!(mac, [
            PathBuf::from("/Applications/DSH.app/Contents/MacOS/dsh-rg"),
            PathBuf::from("/Applications/DSH.app/Contents/MacOS/ripgrep/bin/rg"),
            PathBuf::from("/Applications/DSH.app/Contents/Resources/ripgrep/bin/rg"),
        ]);
        let plain = rg_candidates(Path::new("/usr/local/lib/dsh/bin/dsh"), false);
        assert_eq!(plain, [
            PathBuf::from("/usr/local/lib/dsh/bin/dsh-rg"),
            PathBuf::from("/usr/local/lib/dsh/bin/ripgrep/bin/rg"),
        ]);
    }
}
