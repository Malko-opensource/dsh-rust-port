//! `@deepseek-ai/dsh-tool-bash-persistent` and `@deepseek-ai/dsh-tool-pwsh-persistent`
//! (packages/shell/tool-{bash,pwsh}-persistent): the model-facing persistent
//! `bash` / `pwsh` tool over the owner-scoped PTY seam (`terminals`,
//! `crate::plugins::terminal::TerminalSessionService`).
//!
//! Each owning agent gets one shell, spawned on first use in its working
//! directory and reused by later calls; calls of one owner run one at a
//! time. A command is wrapped between two nonce markers, sent once, and the
//! scrollback is polled until the end marker with its status appears, the
//! shell reads input again without it, the shell exits, or the command
//! deadline fires. A timeout, a cancellation, a failed send and a shell
//! exit reset the owner's shell, so the next call starts fresh.
//!
//! The two packages are deliberate mirrors in the original; one
//! implementation serves both with the dialect's strings and wrapper.
use super::signal::{deadline, js_number, timeout_of, AbortController, AbortReason, AbortSignal};
use super::tool_support::{parameters_schema, parse_arguments, text_outcome, validate_args, Param, ParamType, ToolError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::registries::working_directory::{working_directory, WorkingDirectoryService};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::terminal::{
    ReadRequest, ReadResult, SendRequest, SessionStatus, SpawnRequest, TerminalError, TerminalSessionService, WaitReason,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;

pub const BASH_PACKAGE: &str = "@deepseek-ai/dsh-tool-bash-persistent";
pub const PWSH_PACKAGE: &str = "@deepseek-ai/dsh-tool-pwsh-persistent";

const LOST_PREFIX_MESSAGE: &str = "<response clipped><NOTE>The beginning of this command output was dropped by the terminal scrollback limit. The following text is the earliest retained output.</NOTE>\n";
/// Status trailer of a bash command that never reported an exit code.
const TIMEOUT_STATUS_MARKER: &str = "[Command timed out or OOM]";
/// One page finds a just-emitted completion marker; the full scrollback is
/// assembled only when a command settles or needs partial output.
const SCROLLBACK_PAGE_LINES: f64 = 1_000.0;
const POLL_INTERVAL_MS: u64 = 25;

/// Which of the two mirrored packages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Bash,
    Pwsh,
}

impl Dialect {
    fn package(self) -> &'static str {
        match self {
            Self::Bash => BASH_PACKAGE,
            Self::Pwsh => PWSH_PACKAGE,
        }
    }

    /// The Cordis plugin name, used in configuration errors and disposal reasons.
    fn short(self) -> &'static str {
        match self {
            Self::Bash => "tool-bash-persistent",
            Self::Pwsh => "tool-pwsh-persistent",
        }
    }

    /// The tool name, and the shell word of the reset reasons.
    fn tool(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Pwsh => "pwsh",
        }
    }

    fn truncated_message(self) -> &'static str {
        match self {
            Self::Bash => "<response clipped><NOTE>To save on context only part of this file has been shown to you. You should retry this tool after you have searched inside the file with `grep -n` in order to find the line numbers of what you are looking for.</NOTE>",
            Self::Pwsh => "<response clipped><NOTE>To save on context only part of this file has been shown to you. You should retry this tool after you have searched inside the file with Select-String in order to find the line numbers of what you are looking for.</NOTE>",
        }
    }

    fn reset_message(self) -> &'static str {
        match self {
            Self::Bash => "The persistent bash shell was reset; the next bash call starts from the workspace with a fresh current directory and environment.",
            Self::Pwsh => "The persistent pwsh shell was reset; the next pwsh call starts from the workspace with a fresh current directory and environment.",
        }
    }

    fn timeout_code(self) -> &'static str {
        match self {
            Self::Bash => "PERSISTENT_BASH_TIMEOUT",
            Self::Pwsh => "PERSISTENT_PWSH_TIMEOUT",
        }
    }

    fn default_description(self) -> &'static str {
        match self {
            Self::Bash => "Run commands in a persistent bash shell. State, including the current directory and exported environment variables, persists across calls for this agent.",
            Self::Pwsh => "Run commands in a persistent PowerShell shell. State, including the current directory and exported environment variables, persists across calls for this agent.",
        }
    }

    fn command_description(self) -> &'static str {
        match self {
            Self::Bash => "The bash command to run. Relative path is preferred in the command.",
            Self::Pwsh => "The PowerShell command to run. Relative path is preferred in the command.",
        }
    }

    fn marker_word(self) -> &'static str {
        match self {
            Self::Bash => "BASH",
            Self::Pwsh => "PWSH",
        }
    }

    /// `persistent <shell> <what>`, the reset reasons.
    fn reason(self, what: &str) -> String {
        format!("persistent {} {what}", self.tool())
    }
}

/// `ResolvedConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedConfig {
    pub backend_type: String,
    pub timeout_ms: f64,
    pub max_output_chars: usize,
    pub description: String,
}

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER
}

/// The `Config` schema with its defaults, then `apply`'s checks.
pub fn resolve_config(dialect: Dialect, config: &Value) -> Result<ResolvedConfig, String> {
    let short = dialect.short();
    let empty = serde_json::Map::new();
    let object = match config {
        Value::Null => &empty,
        Value::Object(object) => object,
        _ => return Err(format!("{short}: config must be an object")),
    };
    let text = |key: &str, default: &str| -> Result<String, String> {
        match object.get(key) {
            None | Some(Value::Null) => Ok(default.to_owned()),
            Some(Value::String(value)) => Ok(value.clone()),
            Some(_) => Err(format!("{short}: {key} must be a string")),
        }
    };
    let number = |key: &str, default: f64| -> Result<f64, String> {
        match object.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Number(value)) => Ok(value.as_f64().unwrap_or(f64::NAN)),
            Some(_) => Err(format!("{short}: {key} must be a number")),
        }
    };
    let backend_type = text("backendType", "shell")?;
    let timeout_ms = number("timeoutMs", 300_000.0)?;
    let max_output_chars = number("maxOutputChars", 16_000.0)?;
    let description = text("description", dialect.default_description())?;
    if js_is_blank(&backend_type) {
        return Err(format!("{short}: backendType must be non-empty"));
    }
    if !is_safe_integer(timeout_ms) || timeout_ms <= 0.0 {
        return Err(format!("{short}: timeoutMs must be a positive safe integer"));
    }
    if !is_safe_integer(max_output_chars) || max_output_chars <= 0.0 {
        return Err(format!("{short}: maxOutputChars must be a positive safe integer"));
    }
    if js_is_blank(&description) {
        return Err(format!("{short}: description must be non-empty"));
    }
    Ok(ResolvedConfig {
        backend_type,
        timeout_ms,
        max_output_chars: max_output_chars as usize,
        description,
    })
}

/// `value.trim().length === 0` (JavaScript white space and line terminators).
fn js_is_blank(value: &str) -> bool {
    crate::plugins::permissions::js_trim(value).is_empty()
}

// ---------------------------------------------------------------------------
// Text helpers (UTF-16 semantics where the original measures or slices).

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `truncateWithoutSplittingSurrogatePair(text, maxChars)`.
fn truncate_utf16(text: &str, max: usize) -> String {
    let mut units = 0;
    let mut end = 0;
    for (index, character) in text.char_indices() {
        let width = character.len_utf16();
        if units + width > max {
            break;
        }
        units += width;
        end = index + character.len_utf8();
    }
    text[..end].to_owned()
}

/// `/^\r?\n/` removed once.
fn strip_leading_newline(text: &str) -> &str {
    text.strip_prefix("\r\n").or_else(|| text.strip_prefix('\n')).unwrap_or(text)
}

/// `/\r?\n$/` removed once.
fn strip_trailing_newline(text: &str) -> &str {
    text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text)
}

/// `/(?:\r?\n)+$/` removed.
fn strip_trailing_newlines(text: &str) -> &str {
    let mut text = text;
    loop {
        let stripped = strip_trailing_newline(text);
        if stripped.len() == text.len() {
            return text;
        }
        text = stripped;
    }
}

/// The leading run of ASCII digits (`\d` without the `u` flag).
fn leading_digits(text: &str) -> &str {
    let end = text.bytes().position(|byte| !byte.is_ascii_digit()).unwrap_or(text.len());
    &text[..end]
}

/// `/^(\d+)\r?\n/` (bash) or `/^(\d+) *\r?\n/` (pwsh): the status digits.
fn status_digits(dialect: Dialect, text: &str) -> Option<&str> {
    let digits = leading_digits(text);
    if digits.is_empty() {
        return None;
    }
    let mut rest = &text[digits.len()..];
    if dialect == Dialect::Pwsh {
        rest = rest.trim_start_matches(' ');
    }
    (rest.starts_with('\n') || rest.starts_with("\r\n")).then_some(digits)
}

/// `Number(digits)` of a digit run.
fn js_digits_number(digits: &str) -> f64 {
    digits.parse::<f64>().unwrap_or(f64::NAN)
}

// ---------------------------------------------------------------------------
// Command wrapping and output capture.

/// `CommandMarkers`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandMarkers {
    pub start: String,
    pub end: String,
}

fn markers(dialect: Dialect) -> CommandMarkers {
    let nonce = uuid::Uuid::new_v4();
    let word = dialect.marker_word();
    CommandMarkers {
        start: format!("__DSH_PERSISTENT_{word}_START_{nonce}__"),
        end: format!("__DSH_PERSISTENT_{word}_END_{nonce}:"),
    }
}

/// `quoteForBash`: an ANSI-C quoted word.
fn quote_for_bash(value: &str) -> String {
    let body = value
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    format!("$'{body}'")
}

/// `quoteForPwsh`: the body of a double-quoted string, every character literal.
fn quote_for_pwsh(value: &str) -> String {
    value
        .replace('`', "``")
        .replace('"', "`\"")
        .replace('$', "`$")
        .replace('\r', "")
        .replace('\n', "`n")
        .replace('\x1b', "`e")
}

/// `wrapCommand`: one physical input line.
pub fn wrap_command(dialect: Dialect, command: &str, marker: &CommandMarkers) -> String {
    match dialect {
        Dialect::Bash => format!(
            "printf '%s\\n' {}; eval -- {}; __dsh_persistent_bash_status=$?; printf '%s%s\\n' {} \"$__dsh_persistent_bash_status\"",
            quote_for_bash(&marker.start),
            quote_for_bash(command),
            quote_for_bash(&marker.end),
        ),
        Dialect::Pwsh => format!(
            "Write-Output '{}'; $LASTEXITCODE = $null; $__s = 1; try {{ Invoke-Expression \"{}\"; $__ok = $? }} catch {{ $__ok = $false }}; if ($null -ne $LASTEXITCODE) {{ $__s = [int]$LASTEXITCODE }} else {{ $__s = if ($__ok) {{ 0 }} else {{ 1 }} }}; Write-Output ('{}' + $__s)",
            marker.start,
            quote_for_pwsh(command),
            marker.end,
        ),
    }
}

/// `RetainedOutput`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RetainedOutput {
    pub text: String,
    pub truncated: bool,
}

/// `CapturedOutput`.
#[derive(Clone, Debug, PartialEq)]
pub struct CapturedOutput {
    pub text: String,
    pub incomplete: bool,
    pub exit_code: Option<f64>,
}

/// `trimTrailingNewline` of the dialect.
fn trim_trailing(dialect: Dialect, text: &str) -> String {
    match dialect {
        Dialect::Bash => strip_trailing_newlines(text).to_owned(),
        Dialect::Pwsh => strip_trailing_newline(text).to_owned(),
    }
}

/// `text.slice(start, end)` on byte offsets of ASCII marker boundaries.
fn slice(text: &str, start: usize, end: usize) -> &str {
    if start >= end {
        ""
    } else {
        &text[start..end]
    }
}

/// `commandOutput`: the completed command between the real markers, or
/// `None` while its status digits have not arrived.
pub fn command_output(
    dialect: Dialect,
    snapshot: &RetainedOutput,
    marker: &CommandMarkers,
    wrapper: &str,
) -> Option<CapturedOutput> {
    let text = snapshot.text.as_str();
    // `lastIndexOf` is -1 when absent; `slice(-1 + length)` then starts one
    // short of the marker length (callers only ask once the marker was seen).
    let end = text.rfind(&marker.end);
    let after = match end {
        Some(end) => &text[end + marker.end.len()..],
        None => {
            let skip = marker.end.len() - 1;
            text.char_indices().map(|(index, _)| index).chain([text.len()]).find(|index| *index >= skip).map_or("", |index| &text[index..])
        }
    };
    let status = status_digits(dialect, after)?;
    let end_index = end.unwrap_or(0);
    // `lastIndexOf(start, end)`: an occurrence starting at or before `end`.
    let window_end = (end_index + marker.start.len()).min(text.len());
    let start_marker = text.get(..window_end).and_then(|window| window.rfind(&marker.start));
    let start = start_marker.map_or(0, |found| found + marker.start.len());
    let captured = slice(text, start, end.map_or(0, |end| end));
    let captured = match dialect {
        Dialect::Bash => strip_trailing_newlines(strip_leading_newline(captured)).to_owned(),
        Dialect::Pwsh => {
            let replaced = captured.replace(wrapper, "");
            strip_trailing_newline(strip_leading_newline(&replaced)).to_owned()
        }
    };
    Some(CapturedOutput {
        text: captured,
        incomplete: start_marker.is_none(),
        exit_code: Some(js_digits_number(status)),
    })
}

/// `partialOutput`: what the command printed so far, from the retained
/// scrollback, else from the send's incremental output.
pub fn partial_output(
    dialect: Dialect,
    snapshot: &RetainedOutput,
    marker: &CommandMarkers,
    wrapper: &str,
    fallback: &str,
    fallback_truncated: bool,
) -> CapturedOutput {
    if let Some(start) = snapshot.text.rfind(&marker.start) {
        let after = strip_leading_newline(&snapshot.text[start + marker.start.len()..]);
        return CapturedOutput {
            text: trim_trailing(dialect, after),
            incomplete: false,
            exit_code: None,
        };
    }
    let fallback_start = fallback.rfind(&marker.start);
    let after_start = match fallback_start {
        None => fallback,
        Some(start) => strip_leading_newline(&fallback[start + marker.start.len()..]),
    };
    let before_end = match after_start.rfind(&marker.end) {
        None => after_start,
        Some(end) => &after_start[..end],
    };
    let text = match dialect {
        Dialect::Bash => trim_trailing(dialect, before_end),
        Dialect::Pwsh => trim_trailing(dialect, &before_end.replace(wrapper, "")),
    };
    CapturedOutput {
        text,
        incomplete: fallback_truncated || fallback_start.is_none(),
        exit_code: None,
    }
}

/// `maybeTruncate`.
fn maybe_truncate(dialect: Dialect, content: &str, max: usize, incomplete: bool) -> String {
    let length = utf16_len(content);
    if length <= max && !incomplete {
        return content.to_owned();
    }
    if length <= max {
        format!("{content}{}", dialect.truncated_message())
    } else {
        format!("{}{}", truncate_utf16(content, max), dialect.truncated_message())
    }
}

/// `appendStatusMarker`.
fn append_status_marker(content: String, marker: Option<String>) -> String {
    match marker {
        None => content,
        Some(marker) if content.is_empty() => marker,
        Some(marker) => format!("{content}\n{marker}"),
    }
}

/// `renderCaptured`.
pub fn render_captured(dialect: Dialect, output: &CapturedOutput, max: usize) -> String {
    let rendered = maybe_truncate(dialect, &output.text, max, output.incomplete);
    let with_prefix = if output.incomplete && !output.text.is_empty() {
        format!("{LOST_PREFIX_MESSAGE}{rendered}")
    } else {
        rendered
    };
    let marker = match (dialect, output.exit_code) {
        (Dialect::Bash, Some(code)) => Some(format!("[Command finished with exit code {}]", js_number(code))),
        (Dialect::Pwsh, Some(code)) if code != 0.0 => Some(format!("[exit code: {}]", js_number(code))),
        _ => None,
    };
    append_status_marker(with_prefix, marker)
}

/// `renderShellExitStatus`.
fn render_shell_exit_status(content: String, exit_code: Option<i64>, signal: Option<&str>) -> String {
    let marker = match (signal, exit_code) {
        (Some(signal), _) => format!("[shell killed by signal: {signal}]"),
        (None, Some(code)) => format!("[shell exited: code {code}]"),
        (None, None) => "[shell exited]".to_owned(),
    };
    append_status_marker(content, Some(marker))
}

/// `nextScrollbackOffset`.
fn next_scrollback_offset(page: &ReadResult, offset: f64) -> Option<f64> {
    if page.text.is_empty() || page.line_end <= offset {
        return None;
    }
    Some(page.line_end)
}

// ---------------------------------------------------------------------------
// Failures.

/// A thrown terminal failure as a tool failure: `TerminalError` and the other
/// coded harness errors keep `{ name, code }`; an `AbortError` stays an
/// unclassified cancellation; anything else is a plain `Error`.
pub fn terminal_failure(error: &TerminalError) -> ToolError {
    match (&error.code, error.name.as_str()) {
        (Some(code), name) if name != "Error" && name != "AbortError" && name != "AggregateError" => {
            ToolError::harness(name, code, error.message.clone())
        }
        (_, "AbortError") => ToolError::cancellation(error.message.clone()),
        _ => ToolError::plain(error.message.clone()),
    }
}

/// A failure inside one call, before it becomes the thrown tool error.
enum Failure {
    /// Thrown by the terminal service.
    Terminal(TerminalError),
    /// Thrown by the working-directory service (its message).
    WorkingDirectory(String),
    /// Already a tool failure.
    Tool(ToolError),
}

impl Failure {
    /// Whether the thrown value is the abort of the signal it was handed
    /// (`throw signal.reason`): the service's `AbortError`, or a
    /// working-directory refusal on an aborted signal.
    fn is_abort(&self, aborted: bool) -> bool {
        match self {
            Self::Terminal(error) => error.name == "AbortError" && aborted,
            Self::WorkingDirectory(_) => aborted,
            Self::Tool(_) => false,
        }
    }

    fn into_tool_error(self) -> ToolError {
        match self {
            Self::Terminal(error) => terminal_failure(&error),
            Self::WorkingDirectory(message) => ToolError::plain(message),
            Self::Tool(error) => error,
        }
    }
}

impl From<TerminalError> for Failure {
    fn from(error: TerminalError) -> Self {
        Self::Terminal(error)
    }
}

impl From<ToolError> for Failure {
    fn from(error: ToolError) -> Self {
        Self::Tool(error)
    }
}

/// The thrown value of an aborted signal (`signal.reason`), as a tool failure.
fn reason_failure(reason: &AbortReason) -> ToolError {
    match reason {
        // `TimeoutReason` is a plain `Error` named `TimeoutReason`: no identity.
        AbortReason::Timeout { code, timeout_ms } => {
            ToolError::plain(format!("{code} after {}ms", js_number(*timeout_ms)))
        }
        AbortReason::Other(text) => ToolError::plain(text.clone()),
    }
}

fn key(owner: &AgentRef) -> usize {
    Arc::as_ptr(owner) as *const () as usize
}

// ---------------------------------------------------------------------------
// The owner-scoped shell registry (`persistentShells`).

#[derive(Default)]
struct ShellState {
    /// Each owner's live shell (`pending` and `live` of the original: a
    /// creation is only ever awaited by its own serialized call).
    live: HashMap<usize, (AgentRef, String)>,
    /// Owners whose agent scope already carries the cache cleanup.
    cleanup_installed: HashSet<usize>,
    /// Per-owner FIFO of calls (`queues`).
    queues: HashMap<usize, Arc<tokio::sync::Mutex<()>>>,
}

pub struct Shells {
    me: std::sync::Weak<Shells>,
    dialect: Dialect,
    config: ResolvedConfig,
    terminals: Arc<TerminalSessionService>,
    working_directory: WorkingDirectoryService,
    state: Mutex<ShellState>,
    lifecycle: AbortController,
    /// Shell creations in flight (`creating`).
    creating: watch::Sender<usize>,
}

impl Shells {
    pub fn new(
        dialect: Dialect,
        config: ResolvedConfig,
        terminals: Arc<TerminalSessionService>,
        working_directory: WorkingDirectoryService,
    ) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            dialect,
            config,
            terminals,
            working_directory,
            state: Mutex::default(),
            lifecycle: AbortController::new(),
            creating: watch::channel(0).0,
        })
    }

    /// `close`: kill the session when the owner still lists it.
    async fn close(&self, owner: &AgentRef, id: &str, reason: &str) -> Result<(), TerminalError> {
        if !self.terminals.list(owner).iter().any(|snapshot| snapshot.session_id == id) {
            return Ok(());
        }
        self.terminals.kill(owner, id, reason).await.map(drop)
    }

    /// `reset(owner, reason)`.
    async fn reset(&self, owner: &AgentRef, reason: &str) -> Result<(), ToolError> {
        let id = self.state.lock().unwrap().live.remove(&key(owner)).map(|(_, id)| id);
        if let Some(id) = id {
            self.close(owner, &id, reason).await.map_err(|error| terminal_failure(&error))?;
        }
        Ok(())
    }

    /// The plugin's disposal: abort pending creations, await them, then close every live shell.
    pub async fn dispose(&self) {
        self.lifecycle.abort(AbortReason::Other(format!(
            "{} disposed during shell creation",
            self.dialect.short()
        )));
        let mut creating = self.creating.subscribe();
        let _ = creating.wait_for(|count| *count == 0).await;
        let live: Vec<(AgentRef, String)> = self.state.lock().unwrap().live.values().cloned().collect();
        let reason = format!("{} disposed", self.dialect.short());
        for (owner, id) in &live {
            let _ = self.close(owner, id, &reason).await;
        }
        self.state.lock().unwrap().live.clear();
    }

    /// `get(owner, signal)`: the owner's shell, spawned and initialized on first use.
    async fn get(&self, owner: &AgentRef, signal: &AbortSignal) -> Result<String, Failure> {
        if let Some((_, id)) = self.state.lock().unwrap().live.get(&key(owner)) {
            return Ok(id.clone());
        }
        let combined = AbortSignal::any(vec![signal.clone(), self.lifecycle.signal()]);
        self.creating.send_modify(|count| *count += 1);
        let created = self.create(owner, &combined).await;
        self.creating.send_modify(|count| *count -= 1);
        created
    }

    async fn create(&self, owner: &AgentRef, combined: &AbortSignal) -> Result<String, Failure> {
        let attempt = async {
            let cwd = self
                .working_directory
                .ensure(owner, Some(combined.to_registry()))
                .await
                .map_err(Failure::WorkingDirectory)?;
            let spawned = self
                .terminals
                .spawn(
                    owner,
                    SpawnRequest {
                        r#type: self.config.backend_type.clone(),
                        name: None,
                        cwd: Some(cwd),
                    },
                    Some(combined.to_registry()),
                )
                .await?;
            let id = spawned.session_id;
            let fresh = {
                let mut state = self.state.lock().unwrap();
                state.live.insert(key(owner), (owner.clone(), id.clone()));
                state.cleanup_installed.insert(key(owner))
            };
            if fresh {
                self.install_owner_cleanup(owner);
            }
            if self.dialect == Dialect::Bash {
                // Suppress input echo and history expansion, which would
                // otherwise rewrite `!` sequences or discard the whole wrapper
                // line before bash parses it. The prompt stays the backend's
                // own, so its prompt-based readiness detection keeps working.
                let setup = self.terminals.start_send(
                    owner,
                    &id,
                    SendRequest {
                        text: "stty -echo; set +H".into(),
                        submit: true,
                        signal: Some(combined.to_registry()),
                    },
                )?;
                let result = setup.done().await?;
                if matches!(result.session_status, SessionStatus::Exited { .. }) || result.wait_reason == WaitReason::Timeout {
                    return Err(Failure::Terminal(TerminalError::coded(
                        "persistent bash shell did not accept initialization",
                        "INIT_REJECTED",
                    )));
                }
            }
            Ok(id)
        };
        match attempt.await {
            Ok(id) => Ok(id),
            Err(failure) => {
                // A failing rollback replaces the failure, as the awaited reset throws first.
                self.reset(owner, &self.dialect.reason("initialization failed")).await?;
                Err(failure)
            }
        }
    }

    /// `owner.ctx.effect(() => () => { pending.delete(owner); live.delete(owner) })`.
    fn install_owner_cleanup(&self, owner: &AgentRef) {
        let me = self.me.clone();
        let owner_key = key(owner);
        let _ = owner.context().effect(move || {
            if let Some(shells) = me.upgrade() {
                shells.state.lock().unwrap().live.remove(&owner_key);
            }
        });
    }
}

// ---------------------------------------------------------------------------
// One command (`executeCommand`).

impl Shells {
    fn page(&self, owner: &AgentRef, id: &str, offset: f64) -> Result<ReadResult, TerminalError> {
        self.terminals.read(
            owner,
            id,
            ReadRequest {
                offset: Some(offset),
                count: Some(SCROLLBACK_PAGE_LINES),
            },
        )
    }

    /// `retainedScrollback`: the retained scrollback, newest page first read,
    /// assembled oldest first.
    fn retained(&self, owner: &AgentRef, id: &str, latest: Option<ReadResult>) -> Result<RetainedOutput, TerminalError> {
        let latest = match latest {
            Some(latest) => latest,
            None => self.page(owner, id, 0.0)?,
        };
        let mut pages: Vec<String> = if latest.text.is_empty() { Vec::new() } else { vec![latest.text.clone()] };
        let mut offset = latest.line_end;
        let mut truncated = latest.truncated;
        loop {
            if offset >= latest.total_lines {
                break;
            }
            let page = self.page(owner, id, offset)?;
            truncated |= page.truncated;
            if !page.text.is_empty() {
                pages.insert(0, page.text.clone());
            }
            match next_scrollback_offset(&page, offset) {
                Some(next) if next < page.total_lines => offset = next,
                _ => break,
            }
        }
        Ok(RetainedOutput {
            text: pages.join("\n"),
            truncated,
        })
    }

    /// `respondToSessionExit`: render the exited shell, reset it, and say the next call starts fresh.
    #[allow(clippy::too_many_arguments)]
    async fn respond_to_session_exit(
        &self,
        owner: &AgentRef,
        id: &str,
        exit_code: Option<i64>,
        signal: Option<String>,
        marker: &CommandMarkers,
        wrapper: &str,
        fallback: &str,
        fallback_truncated: bool,
    ) -> Result<String, ToolError> {
        let snapshot = self.retained(owner, id, None).map_err(|error| terminal_failure(&error))?;
        self.reset(owner, &self.dialect.reason("shell exited")).await?;
        let captured = partial_output(self.dialect, &snapshot, marker, wrapper, fallback, fallback_truncated);
        let parts = [
            render_shell_exit_status(
                render_captured(self.dialect, &captured, self.config.max_output_chars),
                exit_code,
                signal.as_deref(),
            ),
            self.dialect.reset_message().to_owned(),
        ];
        Ok(parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n"))
    }

    /// `executeCommand`: the rendered result, or the call's own cancellation
    /// (`ToolError::aborted`, what the pipeline publishes for the empty result).
    pub async fn execute(&self, owner: &AgentRef, command: &str, upstream: &AbortSignal) -> Result<String, ToolError> {
        let dialect = self.dialect;
        let code = dialect.timeout_code();
        let command_deadline = deadline(Some(upstream), self.config.timeout_ms, code).map_err(ToolError::plain)?;
        let signal = command_deadline.signal.clone();
        let id = match self.get(owner, &signal).await {
            Ok(id) => id,
            Err(failure) => {
                // Initialization owns rollback; only this caller's
                // cancellation becomes ABORTED. Any other abort rethrows the
                // reason the service was handed (`throw signal.reason`).
                let combined = signal.reason().or_else(|| self.lifecycle.signal().reason());
                if let Some(reason) = combined.filter(|_| failure.is_abort(true)) {
                    if upstream.reason().as_ref() == Some(&reason) {
                        return Err(ToolError::aborted());
                    }
                    return Err(reason_failure(&reason));
                }
                return Err(failure.into_tool_error());
            }
        };
        let marker = markers(dialect);
        let wrapped = wrap_command(dialect, command, &marker);
        let terminal = |error: TerminalError| terminal_failure(&error);
        let mut first = true;
        let mut fallback = String::new();
        let mut fallback_truncated = false;
        loop {
            // The shell may flip to exited between iterations (a fast `exit`
            // can settle the previous send while its exit event is still in
            // flight); re-observing status before the next send closes that gap.
            let status = self
                .terminals
                .list(owner)
                .into_iter()
                .find(|session| session.session_id == id)
                .map(|session| session.status);
            if let Some(SessionStatus::Exited { exit_code, signal: killed }) = status {
                return self
                    .respond_to_session_exit(owner, &id, exit_code, killed, &marker, &wrapped, &fallback, fallback_truncated)
                    .await;
            }
            let sent = async {
                let operation = self.terminals.start_send(
                    owner,
                    &id,
                    SendRequest {
                        text: if first { wrapped.clone() } else { String::new() },
                        submit: first,
                        signal: Some(signal.to_registry()),
                    },
                )?;
                first = false;
                let result = operation.done().await?;
                Ok::<_, TerminalError>((operation, result))
            }
            .await;
            let (operation, result) = match sent {
                Ok(sent) => sent,
                Err(error) => {
                    self.reset(owner, &dialect.reason("send failed")).await?;
                    return Err(terminal(error));
                }
            };
            let (delta, truncated) = operation.read_output();
            fallback = if delta.is_empty() { result.viewport.clone() } else { fallback + &delta };
            fallback_truncated |= truncated || result.truncated;
            let latest = self.page(owner, &id, 0.0).map_err(terminal)?;
            if let Some(timeout_ms) = timeout_of(&signal, code) {
                let snapshot = self.retained(owner, &id, Some(latest)).map_err(terminal)?;
                let partial = render_captured(
                    dialect,
                    &partial_output(dialect, &snapshot, &marker, &wrapped, &fallback, fallback_truncated),
                    self.config.max_output_chars,
                );
                self.reset(owner, &dialect.reason("command timed out")).await?;
                let partial = match dialect {
                    Dialect::Bash => append_status_marker(partial, Some(TIMEOUT_STATUS_MARKER.to_owned())),
                    Dialect::Pwsh => partial,
                };
                // `Math.round(timeoutMs / 1000)`.
                let seconds = (timeout_ms / 1000.0 + 0.5).floor();
                return Ok([
                    format!(
                        "Your command timed out after {} seconds or experienced an OOM error. Below is partial output:",
                        js_number(seconds)
                    ),
                    partial,
                    dialect.reset_message().to_owned(),
                ]
                .join("\n"));
            }
            if signal.aborted() {
                self.reset(owner, &dialect.reason("command aborted")).await?;
                return Err(ToolError::aborted());
            }
            if latest.text.contains(&marker.end) {
                let snapshot = self.retained(owner, &id, Some(latest.clone())).map_err(terminal)?;
                if let Some(complete) = command_output(dialect, &snapshot, &marker, &wrapped) {
                    return Ok(render_captured(dialect, &complete, self.config.max_output_chars));
                }
            }
            if let SessionStatus::Exited { exit_code, signal: killed } = result.session_status {
                return self
                    .respond_to_session_exit(owner, &id, exit_code, killed, &marker, &wrapped, &fallback, fallback_truncated)
                    .await;
            }
            // The shell reads stdin again (its prompt, or a foreground child's
            // own read) without having printed the end marker: return what was
            // captured instead of spinning until the command deadline.
            if result.wait_reason == WaitReason::StdinRead {
                let snapshot = self.retained(owner, &id, Some(latest)).map_err(terminal)?;
                return Ok(render_captured(
                    dialect,
                    &partial_output(dialect, &snapshot, &marker, &wrapped, &fallback, fallback_truncated),
                    self.config.max_output_chars,
                ));
            }
            tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS)).await;
        }
    }
}

// ---------------------------------------------------------------------------
// The tool and its plugin.

pub struct PersistentTool {
    shells: Arc<Shells>,
}

impl PersistentTool {
    pub fn new(shells: Arc<Shells>) -> Self {
        Self { shells }
    }

    fn params(&self) -> Vec<Param> {
        vec![Param::new("command", ParamType::String, self.shells.dialect.command_description()).required()]
    }

    pub fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: self.shells.dialect.tool().into(),
            description: self.shells.config.description.clone(),
            parameters: parameters_schema(&self.params()),
            defer_loading: false,
        }
    }

    async fn run(&self, call: &ToolInvocation) -> Result<String, ToolError> {
        let args = parse_arguments(&call.arguments);
        let violations = validate_args(&self.params(), &args);
        if !violations.is_empty() {
            return Err(ToolError::args(&violations));
        }
        let command = args["command"].as_str().unwrap_or_default();
        if js_is_blank(command) {
            return Err(ToolError::args(&["command must be a non-empty string".to_owned()]));
        }
        let owner = &call.agent;
        // `serialized(owner, …)`: one call per owner at a time, in arrival order.
        let queue = self
            .shells
            .state
            .lock()
            .unwrap()
            .queues
            .entry(key(owner))
            .or_default()
            .clone();
        let turn = queue.lock().await;
        let result = if *call.signal.borrow() {
            // The pipeline publishes ABORTED for a call cancelled while queued.
            Err(ToolError::aborted())
        } else {
            let upstream = AbortSignal::from_registry(&call.signal, "AbortError: This operation was aborted");
            self.shells.execute(owner, command, &upstream).await
        };
        drop(turn);
        let mut state = self.shells.state.lock().unwrap();
        if state.queues.get(&key(owner)).is_some_and(|tail| Arc::ptr_eq(tail, &queue) && Arc::strong_count(&queue) == 2) {
            state.queues.remove(&key(owner));
        }
        result
    }
}

impl ToolHandler for PersistentTool {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = PersistentTool {
            shells: self.shells.clone(),
        };
        Box::pin(async move {
            match tool.run(&call).await {
                Ok(text) => text_outcome(text.clone(), None, Value::String(text)),
                Err(error) => error.after_body(*call.signal.borrow()).outcome(),
            }
        })
    }
}

struct PersistentPlugin(Dialect);

impl Plugin for PersistentPlugin {
    fn name(&self) -> &str {
        self.0.package()
    }

    fn inject(&self) -> Inject {
        Inject::required(&["tools", "terminals", "workingDirectory"])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let dialect = self.0;
        let config = resolve_config(dialect, &config)?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let terminals = ctx
            .get::<TerminalSessionService>("terminals")
            .ok_or("the terminals service is unavailable")?;
        let working_directory = working_directory(ctx).ok_or("the workingDirectory service is unavailable")?;
        let shells = Shells::new(dialect, config, terminals, working_directory);
        {
            let shells = shells.clone();
            ctx.effect_async(move || Box::pin(async move { shells.dispose().await }))?;
        }
        let tool = Arc::new(PersistentTool::new(shells));
        tools.register(ctx, tool.definition(), Some(tool))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        BASH_PACKAGE => Some(Arc::new(PersistentPlugin(Dialect::Bash))),
        PWSH_PACKAGE => Some(Arc::new(PersistentPlugin(Dialect::Pwsh))),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tool_persistent_tests.rs"]
mod tests;
