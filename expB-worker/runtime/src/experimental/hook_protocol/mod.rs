//! Port of `@deepseek-ai/dsh-hook-protocol` (`packages/experimental/hook-protocol`): the shared command-hook
//! protocol of the Claude Code and Codex hook bridges. `errors.ts`, `types.ts`, `matcher.ts`, `codec.ts`,
//! `merge.ts`, `runner.ts` (over a [`HookShell`] trait standing for `ShellExecutor.resolve/execute`), `events.ts`
//! (the `hook/invoked` and `hook/result` event payloads; the caller appends them) and `detached.ts`
//! (thread-tracked detached runs).
//!
//! Matcher regexes use [`js_regexp::JsRegExp`], a backtracking engine for JavaScript `RegExp` syntax (lookaround and
//! backreferences included), since no JS-semantics regex crate is available offline.

use crate::experimental::webhook::AbortSignal;
pub mod js_regexp;
mod js_regexp_tables;

use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};

pub const HOOK_ERROR_NAME: &str = "HookError";
pub const HOOK_DENIED: &str = "HOOK_DENIED";
pub const HOOK_BLOCKED: &str = "HOOK_BLOCKED";
pub const DEFAULT_HOOK_TIMEOUT_MS: f64 = 600_000.0;
pub const DEFAULT_STDERR_SUMMARY_MAX_CHARS: usize = 500;
const BLOCKING_EXIT_CODE: i64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatcherMode {
    ClaudeCode,
    Codex,
}

impl MatcherMode {
    pub fn as_str(self) -> &'static str {
        match self {
            MatcherMode::ClaudeCode => "claude-code",
            MatcherMode::Codex => "codex",
        }
    }
}

/// `HookDialect` has the same two values as the matcher mode.
pub type HookDialect = MatcherMode;

#[derive(Clone, Debug, PartialEq)]
pub struct CommandHook {
    pub command: String,
    pub timeout_sec: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatcherGroup {
    pub matcher: Option<String>,
    pub hooks: Vec<CommandHook>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approve,
    Allow,
    Block,
    Deny,
    Ask,
}

impl Decision {
    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Approve => "approve",
            Decision::Allow => "allow",
            Decision::Block => "block",
            Decision::Deny => "deny",
            Decision::Ask => "ask",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookOutput {
    pub exit_code: Option<i64>,
    pub stderr: String,
    pub stdout: String,
    pub r#continue: Option<bool>,
    pub stop_reason: Option<String>,
    pub decision: Option<Decision>,
    pub reason: Option<String>,
    pub hook_event_name: Option<String>,
    pub additional_context: Option<String>,
    pub system_message: Option<String>,
    pub updated_input: Option<Map<String, Value>>,
}

fn is_match_all(matcher: Option<&str>) -> bool {
    matches!(matcher, None | Some("") | Some("*"))
}

fn claude_literal(pattern: &str) -> bool {
    !pattern.is_empty()
        && pattern
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '|')
}

fn compile_regex(pattern: &str) -> Option<js_regexp::JsRegExp> {
    js_regexp::JsRegExp::new(pattern).ok()
}

/// `matcherDiagnostic`.
pub fn matcher_diagnostic(matcher: Option<&str>, mode: MatcherMode) -> Option<String> {
    let pattern = matcher.filter(|m| !is_match_all(Some(m)))?;
    if mode == MatcherMode::ClaudeCode && claude_literal(pattern) {
        return None;
    }
    compile_regex(pattern).is_none().then(|| {
        format!(
            "invalid {} regex matcher {}",
            mode.as_str(),
            stringify(&json!(pattern))
        )
    })
}

/// `matchesMatcher`.
pub fn matches_matcher(matcher: Option<&str>, query: &str, mode: MatcherMode) -> bool {
    let Some(pattern) = matcher.filter(|m| !is_match_all(Some(m))) else {
        return true;
    };
    if mode == MatcherMode::ClaudeCode && claude_literal(pattern) {
        return pattern.split('|').any(|alt| alt == query);
    }
    compile_regex(pattern).is_some_and(|re| re.test(query))
}

/// `selectHookGroups`: non-empty matching groups in config order.
pub fn select_hook_groups<'a>(
    groups: Option<&'a [MatcherGroup]>,
    query: &str,
    mode: MatcherMode,
) -> Vec<&'a MatcherGroup> {
    groups
        .unwrap_or_default()
        .iter()
        .filter(|g| !g.hooks.is_empty() && matches_matcher(g.matcher.as_deref(), query, mode))
        .collect()
}

fn js_trim(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(crate::js_text::trim(&units))
}

fn string(obj: &Map<String, Value>, key: &str) -> Option<String> {
    obj.get(key).and_then(Value::as_str).map(str::to_string)
}

/// `parseHookOutput`.
pub fn parse_hook_output(
    exit_code: Option<i64>,
    stdout: &str,
    stderr: &str,
    expected_event_name: Option<&str>,
) -> HookOutput {
    let trimmed_err = js_trim(stderr);
    let trimmed_out = js_trim(stdout);
    let mut output = HookOutput {
        exit_code,
        stderr: trimmed_err.clone(),
        stdout: trimmed_out.clone(),
        ..HookOutput::default()
    };
    if exit_code == Some(BLOCKING_EXIT_CODE) {
        output.decision = Some(Decision::Block);
        if !trimmed_err.is_empty() {
            output.reason = Some(trimmed_err);
        }
    }
    if exit_code == Some(0) && trimmed_out.starts_with('{') {
        if let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(&trimmed_out) {
            apply_structured(&mut output, &parsed, expected_event_name);
        }
    }
    output
}

fn apply_structured(output: &mut HookOutput, parsed: &Map<String, Value>, expected: Option<&str>) {
    if let Some(cont) = parsed.get("continue").and_then(Value::as_bool) {
        output.r#continue = Some(cont);
    }
    if let Some(v) = string(parsed, "stopReason") {
        output.stop_reason = Some(v);
    }
    if let Some(v) = string(parsed, "systemMessage") {
        output.system_message = Some(v);
    }
    match string(parsed, "decision").as_deref() {
        Some("approve") => output.decision = Some(Decision::Approve),
        Some("block") => output.decision = Some(Decision::Block),
        _ => {}
    }
    if let Some(v) = string(parsed, "reason") {
        output.reason = Some(v);
    }
    let Some(Value::Object(hso)) = parsed.get("hookSpecificOutput") else {
        return;
    };
    let event_name = string(hso, "hookEventName");
    if event_name.is_some() {
        output.hook_event_name = event_name.clone();
    }
    if let Some(expected) = expected {
        if event_name.as_deref() != Some(expected) {
            return;
        }
    }
    match string(hso, "permissionDecision").as_deref() {
        Some("allow") => output.decision = Some(Decision::Allow),
        Some("deny") => output.decision = Some(Decision::Deny),
        Some("ask") => output.decision = Some(Decision::Ask),
        _ => {}
    }
    if let Some(v) = string(hso, "permissionDecisionReason") {
        output.reason = Some(v);
    }
    if let Some(v) = string(hso, "additionalContext") {
        output.additional_context = Some(v);
    }
    if let Some(Value::Object(updated)) = hso.get("updatedInput") {
        output.updated_input = Some(updated.clone());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergedDecision {
    Allow,
    Ask,
    Deny,
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MergedHookOutcome {
    pub decision: MergedDecision,
    pub reason: Option<String>,
    pub stop: bool,
    pub stop_reason: Option<String>,
    pub additional_context: Vec<String>,
    pub system_messages: Vec<String>,
}

fn rank(decision: Option<Decision>) -> u8 {
    match decision {
        Some(Decision::Deny | Decision::Block) => 3,
        Some(Decision::Ask) => 2,
        Some(Decision::Approve | Decision::Allow) => 1,
        None => 0,
    }
}

/// `mergeHookOutputs`: the strictest decision wins, with the reasons of that rank joined by blank lines.
pub fn merge_hook_outputs(outputs: &[HookOutput]) -> MergedHookOutcome {
    let mut max_rank = 0;
    let mut reasons: [Vec<String>; 4] = Default::default();
    let mut stop = false;
    let mut stop_reason = None;
    let mut additional_context = Vec::new();
    let mut system_messages = Vec::new();
    for out in outputs {
        let r = rank(out.decision);
        max_rank = max_rank.max(r);
        if r >= 2 {
            if let Some(reason) = out.reason.as_ref().filter(|r| !r.is_empty()) {
                reasons[r as usize].push(reason.clone());
            }
        }
        if out.r#continue == Some(false) && !stop {
            stop = true;
            if out.stop_reason.is_some() {
                stop_reason = out.stop_reason.clone();
            }
        }
        if let Some(c) = out.additional_context.as_ref().filter(|c| !c.is_empty()) {
            additional_context.push(c.clone());
        }
        if let Some(m) = out.system_message.as_ref().filter(|m| !m.is_empty()) {
            system_messages.push(m.clone());
        }
    }
    let list = &reasons[max_rank as usize];
    MergedHookOutcome {
        decision: match max_rank {
            3 => MergedDecision::Deny,
            2 => MergedDecision::Ask,
            1 => MergedDecision::Allow,
            _ => MergedDecision::None,
        },
        reason: (!list.is_empty()).then(|| list.join("\n\n")),
        stop,
        stop_reason,
        additional_context,
        system_messages,
    }
}

/// The `ShellExecRequest` fields `runHook` sets.
#[derive(Clone, Debug)]
pub struct ShellRequest {
    pub command: String,
    pub timeout_ms: f64,
    pub stdin: String,
    pub signal: AbortSignal,
    pub workdir: Option<String>,
    pub env: Option<Vec<(String, String)>>,
}

/// The `ShellRunResult` fields `runHook` reads.
#[derive(Clone, Debug, Default)]
pub struct ShellResult {
    pub exit_code: Option<i64>,
    pub stdout: String,
    pub stderr: String,
}

/// `Pick<ShellExecutor, 'resolve' | 'execute'>` collapsed to one call; an `Err` is the executor's rejection text.
pub trait HookShell {
    fn run(&self, request: ShellRequest) -> Result<ShellResult, String>;
}

pub struct RunHookOptions<'a> {
    pub payload: &'a Value,
    pub env: Option<Vec<(String, String)>>,
    pub cwd: Option<String>,
    pub signal: AbortSignal,
    pub trailing_newline: bool,
    pub default_timeout_ms: f64,
    pub expected_event_name: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct RunHookResult {
    pub output: HookOutput,
    pub duration_ms: f64,
}

/// `runHook`: never fails; an executor error becomes a non-blocking error output.
pub fn run_hook(
    shell: &dyn HookShell,
    hook: &CommandHook,
    options: RunHookOptions<'_>,
    now: &mut dyn FnMut() -> f64,
) -> RunHookResult {
    let started = now();
    let timeout_ms = hook
        .timeout_sec
        .map_or(options.default_timeout_ms, |s| s * 1000.0);
    let mut stdin = stringify(options.payload);
    if options.trailing_newline {
        stdin.push('\n');
    }
    let request = ShellRequest {
        command: hook.command.clone(),
        timeout_ms,
        stdin,
        signal: options.signal.clone(),
        workdir: options.cwd.clone(),
        env: options.env.clone(),
    };
    let output = match shell.run(request) {
        Ok(result) => parse_hook_output(
            result.exit_code,
            &result.stdout,
            &result.stderr,
            options.expected_event_name,
        ),
        Err(message) => parse_hook_output(None, "", &message, None),
    };
    RunHookResult {
        output,
        duration_ms: now() - started,
    }
}

/// `summarizeStderr`: trimmed, cut at `max_chars` UTF-16 units with `…`.
pub fn summarize_stderr(stderr: &str, max_chars: usize) -> Option<String> {
    let units: Vec<u16> = js_trim(stderr).encode_utf16().collect();
    if units.is_empty() {
        return None;
    }
    if units.len() > max_chars {
        Some(format!(
            "{}…",
            String::from_utf16_lossy(&units[..max_chars])
        ))
    } else {
        Some(String::from_utf16_lossy(&units))
    }
}

#[derive(Clone, Debug)]
pub struct HookInvocation {
    pub turn: u64,
    pub point: String,
    pub dialect: HookDialect,
    pub handler_id: String,
    pub matcher: Option<String>,
}

/// `appendHookInvoked`: the `hook/invoked` event data, in the original's key order.
pub fn hook_invoked_event(invocation: &HookInvocation) -> Value {
    let mut data = Map::new();
    data.insert("turn".into(), json!(invocation.turn));
    data.insert("point".into(), json!(invocation.point));
    data.insert("dialect".into(), json!(invocation.dialect.as_str()));
    data.insert("handlerId".into(), json!(invocation.handler_id));
    if let Some(m) = &invocation.matcher {
        data.insert("matcher".into(), json!(m));
    }
    Value::Object(data)
}

pub struct HookResultRecord<'a> {
    pub turn: u64,
    pub point: &'a str,
    pub handler_id: &'a str,
    pub output: &'a HookOutput,
    pub stderr_summary_max_chars: usize,
    pub duration_ms: f64,
}

/// `appendHookResult`: the `hook/result` event data.
pub fn hook_result_event(record: &HookResultRecord<'_>) -> Value {
    let output = record.output;
    let decision = match output.decision {
        Some(d) => d.as_str(),
        None if output.r#continue == Some(false) => "stop",
        None => "pass",
    };
    let mut data = Map::new();
    data.insert("turn".into(), json!(record.turn));
    data.insert("point".into(), json!(record.point));
    data.insert("handlerId".into(), json!(record.handler_id));
    data.insert("decision".into(), json!(decision));
    if let Some(code) = output.exit_code {
        data.insert("exitCode".into(), json!(code));
    }
    if let Some(summary) = summarize_stderr(&output.stderr, record.stderr_summary_max_chars) {
        data.insert("stderrSummary".into(), json!(summary));
    }
    data.insert("durationMs".into(), js_number(record.duration_ms));
    Value::Object(data)
}

/// `JSON.stringify(value)`: ECMAScript number text, string escapes as serde writes them (the same set).
pub fn stringify(value: &Value) -> String {
    fn write(value: &Value, out: &mut String) {
        match value {
            Value::Number(n) => match (n.as_i64(), n.as_u64(), n.as_f64()) {
                (Some(i), _, _) => out.push_str(&i.to_string()),
                (_, Some(u), _) => out.push_str(&u.to_string()),
                (_, _, Some(f)) if f.is_finite() => {
                    out.push_str(&crate::scalar_ops::number_text(f))
                }
                _ => out.push_str("null"),
            },
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(item, out);
                }
                out.push(']');
            }
            Value::Object(map) => {
                out.push('{');
                for (i, (key, item)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&serde_json::to_string(key).unwrap_or_default());
                    out.push(':');
                    write(item, out);
                }
                out.push('}');
            }
            other => out.push_str(&serde_json::to_string(other).unwrap_or_default()),
        }
    }
    let mut out = String::new();
    write(value, &mut out);
    out
}

fn js_number(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    }
}

pub const DETACHED_ABORT_REASON: &str = "hook bridge disposed";

/// A count of running work with a shared completion: every waiter returns once the count reaches zero, however
/// many wait at once.
#[derive(Default)]
pub struct Completion {
    count: Mutex<usize>,
    settled: std::sync::Condvar,
}

/// Decrements its [`Completion`] when the work ends, by return or by panic.
pub struct CompletionGuard(Arc<Completion>);

impl Drop for CompletionGuard {
    fn drop(&mut self) {
        let mut count = self.0.count.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        if *count == 0 {
            self.0.settled.notify_all();
        }
    }
}

impl Completion {
    /// Count one more running piece of work. Call with [`Completion::lock`] held when the start must be atomic
    /// with a check.
    pub fn enter(self: &Arc<Self>, count: &mut usize) -> CompletionGuard {
        *count += 1;
        CompletionGuard(Arc::clone(self))
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, usize> {
        self.count.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Wait until nothing is running.
    pub fn wait(&self) {
        let mut count = self.lock();
        while *count > 0 {
            count = self
                .settled
                .wait(count)
                .unwrap_or_else(|e| e.into_inner());
        }
    }

    pub fn running(&self) -> usize {
        *self.lock()
    }
}

/// `createDetachedRuns`: runs that outlive their hook point, aborted and awaited on `drain`.
#[derive(Clone, Default)]
pub struct DetachedRuns {
    pub signal: AbortSignal,
    inflight: Arc<Completion>,
}

impl DetachedRuns {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start `run` on its own thread and track it until it settles.
    /// Counting and thread start happen under the completion lock, so a concurrent `drain` either waits for the run
    /// or finished before it started (and then the run starts with the signal already aborted).
    pub fn track(&self, run: impl FnOnce() + Send + 'static) {
        let mut count = self.inflight.lock();
        let guard = self.inflight.enter(&mut count);
        std::thread::spawn(move || {
            let _guard = guard;
            run();
        });
    }

    /// Abort with "hook bridge disposed" and wait for every tracked run, including runs tracked meanwhile. Every
    /// concurrent caller waits for the same completion.
    pub fn drain(&self) {
        self.signal.abort(DETACHED_ABORT_REASON);
        self.inflight.wait();
    }

    pub fn inflight(&self) -> usize {
        self.inflight.running()
    }
}

#[cfg(test)]
mod tests;
