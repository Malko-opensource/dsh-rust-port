//! `@deepseek-ai/dsh-tool-fs-search` (packages/fs/tool-fs-search): the
//! model-facing `glob` and `grep` tools over the packaged ripgrep binary.
//!
//! Design note (original 841f76d → Rust):
//! - The original spawns ripgrep through `ctx.subprocess` (dsh-subprocess)
//!   with captured, capped stdout/stderr and a terminate grace period. The
//!   port has no subprocess service yet, so [`run_ripgrep`] spawns the binary
//!   itself with the same argv (`rg --no-config …`), cwd, caps, abort and
//!   SIGTERM → grace → SIGKILL escalation.
//! - Over-cap results are saved by `tools/post-execute` in the original; the
//!   port's tools registry has no such hook, so the handler saves and renders
//!   in one step. No `spillStore` service exists yet, so the save reports the
//!   original's "no ctx.spillStore backend loaded" warning and the text names
//!   no stored file, exactly as the original without a spill backend.
//! - `timeoutMs` (the cooperative `ToolDefinition.timeoutMs`) has no slot in
//!   the port's `ToolDefinition`.
use super::paths;
use super::schema::{checked_arguments, js_trim, ToolFailure};
use super::tool_fs::{blocking, guidance, object_schema, register};
use crate::leaf_modules::output_retention::{Chunk, ItemRetainer, RetainedItems, TextRetainer, TextRetentionStrategy};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Map, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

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
        let config = if config.is_null() { &Value::Object(Map::new()) } else { config };
        if !config.is_object() {
            return Err(format!("expected object but got {}", js_string(config)));
        }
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

/// `resolveRgPath()` of dsh-util-ripgrep: the packaged executable's
/// `<exe>-rg` sidecar (`<name>-rg.exe` beside it on Windows), else the
/// `@vscode/ripgrep` platform package's `bin/rg` found by Node-style
/// `node_modules` lookup from the executable's directory and then from the
/// process directory.
pub fn resolve_rg_path() -> Option<PathBuf> {
    if let Some(path) = RG_OVERRIDE.get_or_init(|| Mutex::new(None)).lock().unwrap().clone() {
        return Some(path);
    }
    let exe = std::env::current_exe().ok()?;
    let sidecar = if cfg!(windows) {
        let stem = exe.file_stem()?.to_string_lossy().into_owned();
        exe.with_file_name(format!("{stem}-rg.exe"))
    } else {
        PathBuf::from(format!("{}-rg", exe.display()))
    };
    if sidecar.is_file() {
        return Some(sidecar);
    }
    let platform = match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "ia32",
        other => other,
    };
    let binary = if cfg!(windows) { "rg.exe" } else { "rg" };
    let relative = Path::new("node_modules")
        .join("@vscode")
        .join(format!("ripgrep-{platform}-{arch}"))
        .join("bin")
        .join(binary);
    let starts = [exe.parent().map(Path::to_path_buf), std::env::current_dir().ok()];
    for start in starts.into_iter().flatten() {
        for dir in start.ancestors() {
            let candidate = dir.join(&relative);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// `RipgrepRun`.
pub struct RipgrepRun {
    pub stdout: String,
    pub no_matches: bool,
    pub workdir: String,
}

/// One captured stream: up to `max` bytes, and whether more were dropped.
#[derive(Default)]
struct Captured {
    bytes: Vec<u8>,
    lossy: bool,
}

fn capture(mut source: impl Read + Send + 'static, max: usize, keep_tail: bool) -> std::thread::JoinHandle<Captured> {
    std::thread::spawn(move || {
        let mut captured = Captured::default();
        let mut buffer = [0u8; 64 * 1024];
        loop {
            match source.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    captured.bytes.extend_from_slice(&buffer[..read]);
                    if captured.bytes.len() > max {
                        captured.lossy = true;
                        if keep_tail {
                            let drop = captured.bytes.len() - max;
                            captured.bytes.drain(..drop);
                        } else {
                            captured.bytes.truncate(max);
                        }
                    }
                }
            }
        }
        captured
    })
}

#[cfg(unix)]
fn signal_name(signal: i32) -> String {
    let name = match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        8 => "SIGFPE",
        9 => "SIGKILL",
        10 => "SIGBUS",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        _ => return format!("{signal}"),
    };
    name.into()
}

fn terminate(child: &mut std::process::Child, grace: Duration) {
    #[cfg(unix)]
    {
        // SAFETY: signalling our own child by pid.
        unsafe {
            libc::kill(child.id() as i32, libc::SIGTERM);
        }
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    #[cfg(not(unix))]
    let _ = grace;
    let _ = child.kill();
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
pub fn run_ripgrep(
    workdir: String,
    signal: &Signal,
    tool: &str,
    argv: &[String],
    raw_output_max_bytes: f64,
    grace_ms: f64,
    stderr_max_bytes: f64,
) -> Result<RipgrepRun, ToolFailure> {
    let is_aborted = || *signal.borrow();
    if is_aborted() {
        return Err(aborted_error(tool));
    }
    let launch_failed =
        || search_error(format!("{tool} could not start its search command (ripgrep launch failed)"), "SEARCH_FAILED");
    let executable = resolve_rg_path().ok_or_else(launch_failed)?;
    let spawned = Command::new(&executable)
        .arg("--no-config")
        .args(argv)
        .current_dir(&workdir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(_) if is_aborted() => return Err(aborted_error(tool)),
        Err(_) => return Err(launch_failed()),
    };
    let stdout = capture(child.stdout.take().expect("piped stdout"), raw_output_max_bytes as usize, false);
    let stderr = capture(child.stderr.take().expect("piped stderr"), stderr_max_bytes as usize, true);
    let grace = Duration::from_millis(grace_ms as u64);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(_) => {
                return Err(search_error(
                    format!("{tool} subprocess failed before reporting an outcome (ripgrep provider failure)"),
                    "SEARCH_FAILED",
                ))
            }
        }
        if is_aborted() {
            terminate(&mut child, grace);
            let _ = child.wait();
            let _ = stdout.join();
            let _ = stderr.join();
            return Err(aborted_error(tool));
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let stdout = stdout.join().unwrap_or_default();
    let stderr = stderr.join().unwrap_or_default();
    if is_aborted() {
        return Err(aborted_error(tool));
    }
    let code = match status.code() {
        Some(code) => code as i64,
        None => {
            #[cfg(unix)]
            let name = {
                use std::os::unix::process::ExitStatusExt;
                status.signal().map_or("(unknown)".to_owned(), signal_name)
            };
            #[cfg(not(unix))]
            let name = "(unknown)".to_owned();
            return Err(search_error(
                format!("{tool} search command was killed by signal {name}"),
                "SEARCH_FAILED",
            ));
        }
    };
    if code != 0 && code != 1 {
        return Err(classify_run_failure(
            tool,
            code,
            &String::from_utf8_lossy(&stderr.bytes),
            stderr.lossy,
        ));
    }
    let narrow = "narrow pattern, path, or include and retry";
    if stdout.lossy {
        return Err(search_error(
            format!("{tool} produced more raw output than the subprocess seam retained within the {}-byte cap; {narrow}", raw_output_max_bytes as u64),
            "SEARCH_RAW_OUTPUT_OVERFLOW",
        ));
    }
    let text = String::from_utf8_lossy(&stdout.bytes).into_owned();
    if text.len() as f64 > raw_output_max_bytes {
        return Err(search_error(
            format!(
                "{tool} produced {} bytes of raw output, over the {}-byte cap; {narrow}",
                text.len(),
                raw_output_max_bytes as u64
            ),
            "SEARCH_RAW_OUTPUT_OVERFLOW",
        ));
    }
    Ok(RipgrepRun {
        stdout: text,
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
pub struct SpillRef {
    pub locator: String,
    pub retrieval_hint: String,
}

/// `trySaveFormattedResult(ctx, exec, suggestedName, content)`. No spill
/// store service exists in the port, so this takes the original's
/// no-backend branch.
fn try_save_formatted_result(ctx: &Context, call: &ToolInvocation, _suggested: &str, _content: &str) -> Option<SpillRef> {
    let _session = call.agent.id();
    ctx.warn(format!(
        "tool-fs-search: no ctx.spillStore backend loaded; complete {} result not saved",
        call.name
    ));
    None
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
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (index, path) in all.iter().enumerate() {
        let key = top_level_segment(relative_to_search_root(path, root));
        match groups.iter_mut().find(|(k, _)| k == key) {
            Some((_, items)) => items.push(index),
            None => groups.push((key.to_owned(), vec![index])),
        }
    }
    let mut taken: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut active: Vec<(usize, usize)> = (0..groups.len()).map(|g| (g, 0)).collect();
    let mut count = 0;
    while !active.is_empty() && count < max_items {
        let mut next = Vec::new();
        for (group, index) in active {
            if count >= max_items {
                break;
            }
            count += 1;
            let path = groups[group].1[index];
            match taken.iter_mut().find(|(g, _)| *g == group) {
                Some((_, bucket)) => bucket.push(path),
                None => taken.push((group, vec![path])),
            }
            if index + 1 < groups[group].1.len() {
                next.push((group, index + 1));
            }
        }
        active = next;
    }
    GlobSample {
        items: taken.iter().flat_map(|(_, b)| b.iter().map(|&i| all[i].clone())).collect(),
        shown: taken.len(),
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

fn session_workdir(call: &ToolInvocation) -> String {
    // `ctx.workingDirectory.ensure(exec.agent)`: the agent's directory.
    call.agent.cwd()
}

fn text_outcome(text: String, meta: Value) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": text})],
        is_error: false,
        meta: Some(crate::plugins::fs::schema::js_json(meta)),
    }
}

struct GlobTool {
    ctx: Context,
    config: SearchConfig,
    parameters: Value,
}

impl GlobTool {
    fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let input = parse_glob_args(&args)?;
        let c = &self.config;
        let run = run_ripgrep(
            session_workdir(call),
            &call.signal,
            "glob",
            &build_glob_command(&input),
            c.raw_output_max_bytes,
            c.grace_ms,
            c.stderr_max_bytes,
        )?;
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
        let spill = if all.len() > c.glob_max_results as usize {
            try_save_formatted_result(&self.ctx, call, "glob-results.txt", &all.join("\n"))
        } else {
            None
        };
        let (items, truncated) = glob_card_page(&all, c, &root);
        Ok(text_outcome(
            render_glob_paths(&all, c, &root, spill.as_ref()),
            glob_search_meta(&items, truncated, all.len(), c.search_meta_max_bytes),
        ))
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
    let mut groups: Vec<(&str, Vec<&GrepMatch>)> = Vec::new();
    for m in matches {
        match groups.iter_mut().find(|(path, _)| *path == m.path) {
            Some((_, group)) => group.push(m),
            None => groups.push((&m.path, vec![m])),
        }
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
    fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let input = parse_grep_args(&args)?;
        let c = &self.config;
        let run = run_ripgrep(
            session_workdir(call),
            &call.signal,
            "grep",
            &build_grep_command(&input),
            c.raw_output_max_bytes,
            c.grace_ms,
            c.stderr_max_bytes,
        )?;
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
        let spill = if matches.len() as f64 > c.grep_max_matches {
            let previewed: Vec<GrepMatch> = matches
                .iter()
                .map(|m| GrepMatch {
                    line: preview_line(&m.line, c.grep_max_line_bytes),
                    ..m.clone()
                })
                .collect();
            let count = matches.len() as f64;
            try_save_formatted_result(
                &self.ctx,
                call,
                "grep-results.txt",
                &format!("Found {} {}\n\n{}", js_num(count), match_noun(count), format_grep_matches(&previewed)),
            )
        } else {
            None
        };
        let retained = retain_grep_matches(&matches, c.grep_max_matches, c.grep_max_line_bytes);
        Ok(text_outcome(
            format_retained_grep(&retained, spill.as_ref()),
            grep_search_meta(&retained, c.search_meta_max_bytes),
        ))
    }
}

struct Handler<T>(Arc<T>);

impl ToolHandler for Handler<GlobTool> {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move { blocking(move || tool.run(&call).unwrap_or_else(|f| f.outcome())).await })
    }
}

impl ToolHandler for Handler<GrepTool> {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move { blocking(move || tool.run(&call).unwrap_or_else(|f| f.outcome())).await })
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
