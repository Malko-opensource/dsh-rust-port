//! `@deepseek-ai/dsh-tool-bash` (packages/shell/tool-bash): the model-facing
//! `bash` tool over the `shell` executor, with background and promoted runs
//! through `jobs`, `DSH_*` facts from `shellEnv`, sandbox escalation through
//! `sandboxPolicy` and `approval`, and the rendered result markers.
use super::bash_local::fresh_signal;
use super::collector::CollectedOutput;
use super::jobs::{text, wire, JobsService};
use crate::plugins::permissions::sandbox::{
    approve_escalation, escalation_hint_marker, sandbox_denial_marker,
    sandbox_permissions_description, EscalationApproval, EscalationFailure, EscalationRequest,
    SandboxError, ESCALATION_TARGETS,
};
use crate::plugins::permissions::{js_trim, ApprovalService, SandboxPolicyService};
use super::shell::{
    Expiry, ProcessStatus, SandboxExecutionPolicy, ShellExecRequest, ShellExecSpec,
    ShellExecution, ShellRunResult, ShellSandboxInfo, ShellService,
};
use super::shell_env::{ShellEnvExecution, ShellEnvRegistry};
use super::signal::{js_number, AbortReason, AbortSignal};
use super::subprocess::{spawn_failure, ErrorValue, Rejection, DSH_ENV_PREFIX};
use super::tool_support::{
    js_value, parameters_schema, parse_arguments, text_outcome, validate_args, Param, ParamType, ToolError,
    TOOL_CONTEXT_UNAVAILABLE,
};
use crate::plugin_host::registries::working_directory::{working_directory, WorkingDirectoryService};
use crate::job_output_pump::{OutputSource, SourceRead};
use crate::job_output_ring::Channel;
use crate::local_jobs::{Hooks, JobRequest, Outcome, TerminalStatus, ToolCall};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, ToolScope, Tools,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, Effect, FiberState};
use crate::wire::{WireNumber, WireText};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-bash";
pub const PWSH_PACKAGE: &str = "@deepseek-ai/dsh-tool-pwsh";

/// The schema enum of `sandbox_permissions` (`ESCALATION_TARGETS`).
pub fn escalation_targets() -> Vec<&'static str> {
    ESCALATION_TARGETS.iter().map(|mode| mode.as_str()).collect()
}

/// A `SandboxError` thrown out of `execute` (its name and code reach the result).
fn sandbox_error(error: SandboxError) -> ToolError {
    ToolError::harness(error.name, error.code, error.message)
}

/// `validateEscalationArgs` of the permissions seam, thrown as a tool error.
fn validate_escalation_args(sandbox_permissions: Option<&str>, justification: Option<&str>) -> Result<(), ToolError> {
    crate::plugins::permissions::sandbox::validate_escalation_args(sandbox_permissions, justification)
        .map_err(sandbox_error)
}


/// Which model-facing shell tool a fiber registers: `dsh-tool-bash`, or its
/// deliberate mirror `dsh-tool-pwsh` (packages/shell/tool-pwsh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    Bash,
    Pwsh,
}

impl Flavor {
    /// Tool name, job kind, and the program `subprocessSpawnFailure` names.
    pub fn tool(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Pwsh => "pwsh",
        }
    }

    fn package(self) -> &'static str {
        match self {
            Self::Bash => PACKAGE,
            Self::Pwsh => PWSH_PACKAGE,
        }
    }

    fn description(self, windows_sandbox: bool) -> String {
        match self {
            Self::Bash => bash_description(),
            Self::Pwsh => pwsh_description(windows_sandbox),
        }
    }

    fn section(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Bash => (
                "tool:bash",
                "TOOL_BASH",
                "Check the [exit code: N] marker on every bash result; investigate failures before moving on.",
            ),
            Self::Pwsh => (
                "tool:pwsh",
                "TOOL_PWSH",
                "Non-zero exits are reported as `[exit code: N]` markers; investigate failures before moving on. \
On Windows a killed process settles as `[exit code: 1]` without a signal marker; treat a bare exit 1 after an interruption as a termination, not a command failure.",
            ),
        }
    }
}

/// The `pwsh` tool description (`pwshDescription(windowsSandbox)`).
pub fn pwsh_description(windows_sandbox: bool) -> String {
    let base = "Execute a PowerShell command (`pwsh -Command`) and return its stdout/stderr. \
Each call runs in a fresh pwsh process; pass `workdir` instead of using `cd`. Paths use native Windows form (`C:\\...`); read environment \
variables with `$env:NAME`. \
Managed `$env:DSH_*` variables expose current harness environment facts. \
Long output is truncated to its tail; the full output is saved to a file whose path is reported when available. \
On Windows a force-killed command settles as `[exit code: 1]` without a signal marker — treat it as an interruption, not a command failure. \
Provide `description` before `command` in the arguments. \
Before any delete or move, verify that the resolved absolute target path is the intended one; never run it against a computed path you have not checked. \
Do not assign to automatic variables such as `$HOME`; variable names are case-insensitive, so `$home` is the same read-only variable. \
Commands may run under a file sandbox; a blocked file operation is reported as `[sandbox: file access denied under <mode> mode]`, a policy denial: do not retry another way.";
    if !windows_sandbox {
        return base.into();
    }
    format!("{base} Under the Windows sandbox, read-only pwsh runs in PowerShell ConstrainedLanguage mode, while \
workspace-write stays in FullLanguage unless host policy says otherwise. In read-only, prefer cmdlets and core types (`[string]`, `[datetime]`, `[regex]`, `[guid]`); \
.NET static calls (`[System.IO.*]::`, `[math]::`), `Add-Type`, COM objects, and reflection fail \
with \"only core types\" errors. `-f` formatting, property access, and core cmdlets work. \
In both confined modes, programs cannot open named pipes, so a command that captures another \
program's output through piped stdio (Node.js `child_process.spawn`/`exec` with the default \
`stdio: 'pipe'`) fails with EPERM, while `stdio: 'inherit'` and `stdio: 'ignore'` spawns \
work and PowerShell's own pipelines are unaffected. That EPERM is the documented boundary: \
do not retry the command another way — escalate the exact command once or restructure it to \
avoid capturing output.")
}

/// The `bash` tool description (`bashDescription()`).
pub fn bash_description() -> String {
    format!(
        "Execute a bash command (`bash -c`) and return its stdout/stderr. \
Each call runs in a fresh shell; pass `workdir` instead of using `cd`. \
Managed `${DSH_ENV_PREFIX}*` variables expose current harness environment facts. \
Long output is truncated to its tail; the full output is saved to a file whose path is reported when available. \
Provide `description` before `command` in the arguments. \
Before any delete or move, verify that the resolved absolute target path is the intended one; never run it against a computed path you have not checked. \
An unset variable expands to an empty string, so guard variables in such paths with `${{VAR:?}}`. \
Commands may run under a file sandbox; a blocked file operation is reported as `[sandbox: file access denied under <mode> mode]`, a policy denial: do not retry another way."
    )
}

// ---------------------------------------------------------------- render.ts

fn stream_text(output: &CollectedOutput) -> String {
    if !output.truncated {
        return output.text.clone();
    }
    format!(
        "{}\n[output truncated; full output: {}]",
        output.text,
        output.spill_path.as_deref().unwrap_or("(unavailable)")
    )
}

/// The canonical foreground value (`kind: 'foreground'`).
#[derive(Clone, Debug, PartialEq)]
pub struct Foreground {
    pub cwd: String,
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub aborted: bool,
    pub timeout_ms: f64,
    pub stdout: CollectedOutput,
    pub stderr: CollectedOutput,
    pub sandbox: Option<ShellSandboxInfo>,
    pub stopped: Option<String>,
}

impl Foreground {
    /// `{ kind: 'foreground', ...canonicalBashResult(result, cwd), stopped? }`.
    fn canonical(&self) -> Value {
        let stream = |output: &CollectedOutput| {
            let mut value = json!({"text": output.text, "truncated": output.truncated});
            if let Some(path) = &output.spill_path {
                value["spillPath"] = path.clone().into();
            }
            value
        };
        let mut value = json!({
            "kind": "foreground",
            "cwd": self.cwd,
            "exitCode": self.exit_code,
            "signal": self.signal,
            "timedOut": self.timed_out,
            "aborted": self.aborted,
            "timeoutMs": js_value(self.timeout_ms),
            "stdout": stream(&self.stdout),
            "stderr": stream(&self.stderr),
        });
        if let Some(sandbox) = &self.sandbox {
            let mut info = json!({"mode": sandbox.mode.as_str(), "denied": sandbox.denied});
            if let Some(enforcement) = &sandbox.enforcement {
                info["enforcement"] = enforcement.clone().into();
            }
            if let Some(runner_failed) = sandbox.runner_failed {
                info["runnerFailed"] = runner_failed.into();
            }
            value["sandbox"] = info;
        }
        if let Some(stopped) = &self.stopped {
            value["stopped"] = stopped.clone().into();
        }
        value
    }

    fn of(result: ShellRunResult, cwd: &str, stopped: Option<String>) -> Self {
        Self {
            cwd: cwd.to_owned(),
            exit_code: result.exit_code,
            signal: result.signal,
            timed_out: result.timed_out,
            aborted: result.aborted,
            timeout_ms: result.timeout_ms,
            stdout: result.stdout,
            stderr: result.stderr,
            sandbox: result.sandbox,
            stopped,
        }
    }
}

/// `renderResult`.
pub fn render_result(result: &Foreground, escalation_modes: &[&str]) -> String {
    let out = stream_text(&result.stdout);
    let err = stream_text(&result.stderr);
    let mut body = out;
    if !err.is_empty() {
        if !body.is_empty() && !body.ends_with('\n') {
            body.push('\n');
        }
        body.push_str("[stderr]\n");
        body.push_str(&err);
    }
    if body.is_empty() {
        body = "(no output)".into();
    }
    let mut markers = Vec::new();
    if let Some(sandbox) = result.sandbox.as_ref().filter(|sandbox| sandbox.denied) {
        markers.push(sandbox_denial_marker(sandbox.mode));
        if !escalation_modes.is_empty() {
            markers.push(escalation_hint_marker("command"));
        }
    }
    if result.timed_out {
        markers.push(format!("[timed out after {}ms]", js_number(result.timeout_ms)));
    }
    if let Some(stopped) = &result.stopped {
        markers.push(format!("[stopped: {stopped}]"));
    }
    match (&result.signal, result.exit_code) {
        (Some(signal), _) => markers.push(format!("[killed by signal: {signal}]")),
        (None, Some(0)) => {}
        (None, code) => markers.push(format!(
            "[exit code: {}]",
            code.map_or_else(|| "null".to_owned(), |code| code.to_string())
        )),
    }
    if markers.is_empty() {
        return body;
    }
    if !body.ends_with('\n') {
        body.push('\n');
    }
    body + &markers.join("\n")
}

/// `renderPromoted`.
pub fn render_promoted(job_id: &str, timeout_ms: f64, output: &str) -> String {
    let body = if output.is_empty() {
        String::new()
    } else if output.ends_with('\n') {
        output.to_owned()
    } else {
        format!("{output}\n")
    };
    format!(
        "{body}[still running after {}ms; moved to background job {job_id}]",
        js_number(timeout_ms)
    )
}

const RUNNER_FAILED: &str = "the command did not run; this is a sandbox problem, not a command failure]";

/// `renderJobRead`.
pub fn render_job_read(
    delta: &str,
    lossy: bool,
    spill_paths: &[String],
    sandbox: Option<&ShellSandboxInfo>,
    escalation_modes: &[&str],
) -> String {
    let mut notices = Vec::new();
    if lossy {
        notices.push(format!(
            "[some output was dropped from memory; full output: {}]",
            if spill_paths.is_empty() {
                "(unavailable)".to_owned()
            } else {
                spill_paths.join(", ")
            }
        ));
    }
    match sandbox {
        Some(sandbox) if sandbox.runner_failed == Some(true) => notices.push(format!(
            "[sandbox: the sandbox runner itself failed under {} mode — {RUNNER_FAILED}",
            sandbox.mode
        )),
        Some(sandbox) if sandbox.denied => {
            notices.push(sandbox_denial_marker(sandbox.mode));
            if !escalation_modes.is_empty() {
                notices.push(escalation_hint_marker("command"));
            }
        }
        _ => {}
    }
    if notices.is_empty() {
        return delta.to_owned();
    }
    let separator = if !delta.is_empty() && !delta.ends_with('\n') { "\n" } else { "" };
    format!("{delta}{separator}{}", notices.join("\n"))
}

// ------------------------------------------------------------ background.ts

fn sandbox_notes(sandbox: Option<&ShellSandboxInfo>, escalation_modes: &[&str]) -> Vec<String> {
    match sandbox {
        Some(sandbox) if sandbox.runner_failed == Some(true) => vec![format!(
            "[sandbox: the sandbox runner itself failed under {} mode — {RUNNER_FAILED}",
            sandbox.mode
        )],
        Some(sandbox) if sandbox.denied => {
            let mut notes = vec![sandbox_denial_marker(sandbox.mode)];
            if !escalation_modes.is_empty() {
                notes.push(escalation_hint_marker("command"));
            }
            notes
        }
        _ => Vec::new(),
    }
}

/// `processOutcome`: the job outcome of a settled process.
pub fn process_outcome(process: &ShellExecution, escalation_modes: &[&str]) -> Outcome {
    let (status, detail, exit_code) = if process.status() == ProcessStatus::Killed {
        let detail = match process.signal() {
            Some(signal) => format!("signal: {signal}"),
            None => "killed before exit".into(),
        };
        (TerminalStatus::Killed, detail, None)
    } else {
        let code = process.exit_code().unwrap_or(0);
        (
            TerminalStatus::Completed,
            format!("exit code: {code}"),
            WireNumber::from_finite(code as f64),
        )
    };
    let notes = sandbox_notes(process.sandbox().as_ref(), escalation_modes);
    let detail = if notes.is_empty() {
        detail
    } else {
        format!("{detail}; {}", notes.join(" "))
    };
    Outcome {
        status,
        detail: Some(wire(&detail)),
        exit_code,
        result: None,
    }
}

type Slot = Arc<Mutex<Option<ShellExecution>>>;

/// `processSources`: stdout and stderr pull sources over the live process.
pub fn process_sources(process: &Slot) -> Vec<OutputSource> {
    let source = |channel: Channel| {
        let process = process.clone();
        OutputSource::new(Some(channel), move |from_byte| {
            let live = process.lock().unwrap().clone();
            let read = match live {
                None => {
                    return Ok(SourceRead {
                        text: WireText(Vec::new()),
                        next_offset: from_byte,
                        lossy: false,
                        spill_path: None,
                    })
                }
                Some(live) => match channel {
                    Channel::Stderr => live.observed_stderr().read_from(from_byte),
                    _ => live.observed_stdout().read_from(from_byte),
                },
            };
            Ok(SourceRead {
                text: wire(&read.text),
                next_offset: read.next_offset,
                lossy: read.lossy,
                spill_path: read.spill_path.as_deref().map(wire),
            })
        })
    };
    vec![source(Channel::Stdout), source(Channel::Stderr)]
}

/// `ringDelta`: chunks merged as stdout then a marked stderr section.
pub fn ring_delta(chunks: &[Value]) -> String {
    let channel = |chunk: &Value| chunk["channel"].as_str().map(str::to_owned);
    let out: String = chunks
        .iter()
        .filter(|chunk| channel(chunk).as_deref() != Some("stderr"))
        .filter_map(|chunk| chunk["text"].as_str())
        .collect();
    let err: String = chunks
        .iter()
        .filter(|chunk| channel(chunk).as_deref() == Some("stderr"))
        .filter_map(|chunk| chunk["text"].as_str())
        .collect();
    let separator = if !out.is_empty() && !out.ends_with('\n') { "\n" } else { "" };
    if err.is_empty() {
        out
    } else {
        format!("{out}{separator}[stderr]\n{err}")
    }
}

/// The message of a thrown value (`error instanceof Error ? error.message : String(error)`).
fn rejection_message(rejection: &Rejection) -> String {
    match rejection {
        Rejection::Error(error) => error.message.clone(),
        Rejection::Aborted(AbortReason::Timeout { code, timeout_ms }) => {
            format!("{code} after {}ms", js_number(*timeout_ms))
        }
        Rejection::Aborted(AbortReason::Other(reason)) => reason.clone(),
    }
}

/// `launchFailure(error, exec.signal)`: the caller's own abort reason passes
/// through unclassified (the pipeline then stamps it `ABORTED`); anything
/// else after `subprocessSpawnFailure` classification.
fn launch_failure(rejection: &Rejection, signal: &AbortSignal, program: &str) -> ToolError {
    match (rejection, signal.reason()) {
        (Rejection::Aborted(reason), Some(current)) if *reason == current => {
            ToolError::cancellation(rejection_message(rejection))
        }
        (Rejection::Error(error), _) => tool_error(&spawn_failure(error, program)),
        (Rejection::Aborted(_), _) => ToolError::plain(rejection_message(rejection)),
    }
}

/// A plain `Error` keeps no identity; harness errors keep `{ name, code }`.
pub fn tool_error(error: &ErrorValue) -> ToolError {
    // `errorInfo`: every coded harness error keeps its identity (Subprocess*,
    // Sandbox*, ShellEnv*, Job*, …); platform errno errors and AbortError do not.
    match (&error.code, error.name.as_str()) {
        (Some(code), name) if name != "Error" && name != "AbortError" => {
            ToolError::harness(name, code, error.message.clone())
        }
        (_, "AbortError") => ToolError::cancellation(error.message.clone()),
        _ => ToolError::plain(error.message.clone()),
    }
}

struct StartedJob {
    id: String,
    process: Slot,
    stopped: Arc<Mutex<Option<String>>>,
    failure: Arc<Mutex<Option<Rejection>>>,
}

// ----------------------------------------------------------------- index.ts

/// What the tool advertises (`AdvertisedArgs`).
#[derive(Clone, Copy)]
struct Advertised {
    escalation: bool,
    background: bool,
}

#[derive(Default)]
struct BashArgs {
    command: String,
    description: String,
    timeout_ms: Option<f64>,
    workdir: Option<String>,
    run_in_background: Option<bool>,
    sandbox_permissions: Option<String>,
    justification: Option<String>,
}

impl BashArgs {
    fn from(value: &Value) -> Self {
        let text = |key: &str| value[key].as_str().map(str::to_owned);
        Self {
            command: text("command").unwrap_or_default(),
            description: text("description").unwrap_or_default(),
            timeout_ms: value["timeoutMs"].as_f64(),
            workdir: text("workdir"),
            run_in_background: value["run_in_background"].as_bool(),
            sandbox_permissions: text("sandbox_permissions"),
            justification: text("justification"),
        }
    }
}

/// `rejectUnadvertisedArgs`.
fn reject_unadvertised(args: &BashArgs, advertised: Advertised) -> Result<(), ToolError> {
    if !advertised.escalation
        && (args.sandbox_permissions.is_some()
            || !args.justification.as_deref().unwrap_or("").trim().is_empty())
    {
        return Err(ToolError::args(&[
            "sandbox_permissions and justification are not available in this composition (no sandboxing executor to escalate)".into(),
        ]));
    }
    if !advertised.background && args.run_in_background == Some(true) {
        return Err(ToolError::args(&[
            "run_in_background is disabled for this deployment (enableRunInBackground: false)".into(),
        ]));
    }
    Ok(())
}

/// `validateBashArgs`.
fn validate_bash_args(args: &BashArgs, effective_mode: Option<&str>, advertised: Advertised) -> Result<(), ToolError> {
    if args.command.trim().is_empty() {
        return Err(ToolError::args(&["invalid command: expected a non-empty string".into()]));
    }
    if args.description.trim().is_empty() {
        return Err(ToolError::args(&["invalid description: expected a non-empty string".into()]));
    }
    if let Some(timeout) = args.timeout_ms {
        if !timeout.is_finite() || timeout <= 0.0 {
            return Err(ToolError::args(&[format!(
                "invalid timeoutMs: expected a positive number, got {}",
                super::signal::json_number(timeout)
            )]));
        }
    }
    reject_unadvertised(args, advertised)?;
    if args.sandbox_permissions.is_some() && args.sandbox_permissions.as_deref() == effective_mode {
        return Ok(());
    }
    let justification = if args.sandbox_permissions.is_none()
        && args.justification.as_deref().map(js_trim) == Some("")
    {
        None
    } else {
        args.justification.as_deref()
    };
    validate_escalation_args(args.sandbox_permissions.as_deref(), justification)
}

/// `validatePwshArgs`: validated before the sandbox policy, escalation arguments as given.
fn validate_pwsh_args(args: &BashArgs, advertised: Advertised) -> Result<(), ToolError> {
    if args.command.trim().is_empty() {
        return Err(ToolError::args(&["invalid command: expected a non-empty string".into()]));
    }
    if args.description.trim().is_empty() {
        return Err(ToolError::args(&["invalid description: expected a non-empty string".into()]));
    }
    if let Some(timeout) = args.timeout_ms {
        if !timeout.is_finite() || timeout <= 0.0 {
            return Err(ToolError::args(&[format!(
                "invalid timeoutMs: expected a positive number, got {}",
                super::signal::json_number(timeout)
            )]));
        }
    }
    reject_unadvertised(args, advertised)?;
    validate_escalation_args(args.sandbox_permissions.as_deref(), args.justification.as_deref())
}

/// `path.resolve(sessionCwd, modelWorkdir)` of the host platform (tool-pwsh).
fn resolve_path(base: &str, path: &str) -> String {
    let cwd = || std::env::current_dir().map(|dir| dir.to_string_lossy().into_owned()).unwrap_or_default();
    if cfg!(windows) {
        win32_resolve(&[base, path], &cwd, &|name| std::env::var(name).ok())
    } else {
        posix_resolve(&[base, path], &cwd)
    }
}

/// Node's `normalizeString(path, allowAboveRoot, separator, isPathSeparator)`.
fn normalize_string(path: &[char], allow_above_root: bool, separator: char, is_separator: &dyn Fn(char) -> bool) -> String {
    let mut res: Vec<char> = Vec::new();
    let mut last_segment_length = 0usize;
    let mut last_slash: isize = -1;
    let mut dots: i32 = 0;
    let mut code = '\0';
    let mut i = 0usize;
    while i <= path.len() {
        if i < path.len() {
            code = path[i];
        } else if is_separator(code) {
            break;
        } else {
            code = '/';
        }
        if is_separator(code) {
            if last_slash == i as isize - 1 || dots == 1 {
                // NOOP
            } else if dots == 2 {
                let dotted = res.len() >= 2
                    && last_segment_length == 2
                    && res[res.len() - 1] == '.'
                    && res[res.len() - 2] == '.';
                let mut handled = false;
                if !dotted {
                    if res.len() > 2 {
                        match res.iter().rposition(|c| *c == separator) {
                            None => {
                                res.clear();
                                last_segment_length = 0;
                            }
                            Some(index) => {
                                res.truncate(index);
                                last_segment_length = match res.iter().rposition(|c| *c == separator) {
                                    Some(p) => res.len() - 1 - p,
                                    None => res.len(),
                                };
                            }
                        }
                        handled = true;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        handled = true;
                    }
                }
                if handled {
                    last_slash = i as isize;
                    dots = 0;
                    i += 1;
                    continue;
                }
                if allow_above_root {
                    if !res.is_empty() {
                        res.push(separator);
                    }
                    res.extend(['.', '.']);
                    last_segment_length = 2;
                }
            } else {
                let segment = &path[(last_slash + 1) as usize..i];
                if !res.is_empty() {
                    res.push(separator);
                }
                res.extend_from_slice(segment);
                last_segment_length = (i as isize - last_slash - 1) as usize;
            }
            last_slash = i as isize;
            dots = 0;
        } else if code == '.' && dots != -1 {
            dots += 1;
        } else {
            dots = -1;
        }
        i += 1;
    }
    res.into_iter().collect()
}

/// `path.posix.resolve(...paths)`.
fn posix_resolve(paths: &[&str], cwd: &dyn Fn() -> String) -> String {
    let mut resolved = String::new();
    let mut absolute = false;
    let mut index = paths.len() as isize - 1;
    while index >= -1 && !absolute {
        let path = if index >= 0 { paths[index as usize].to_owned() } else { cwd() };
        index -= 1;
        if path.is_empty() {
            continue;
        }
        resolved = format!("{path}/{resolved}");
        absolute = path.starts_with('/');
    }
    let chars: Vec<char> = resolved.chars().collect();
    let normalized = normalize_string(&chars, !absolute, '/', &|c| c == '/');
    if absolute {
        format!("/{normalized}")
    } else if normalized.is_empty() {
        ".".into()
    } else {
        normalized
    }
}

/// `path.win32.resolve(...paths)`, with `process.cwd()` and the per-drive
/// `=X:` environment entries injected.
fn win32_resolve(paths: &[&str], cwd: &dyn Fn() -> String, env: &dyn Fn(&str) -> Option<String>) -> String {
    let is_separator = |c: char| c == '/' || c == '\\';
    let mut resolved_device = String::new();
    let mut resolved_tail = String::new();
    let mut resolved_absolute = false;
    let mut index = paths.len() as isize - 1;
    while index >= -1 {
        let path: String = if index >= 0 {
            let path = paths[index as usize];
            if path.is_empty() {
                index -= 1;
                continue;
            }
            path.to_owned()
        } else if resolved_device.is_empty() {
            cwd()
        } else {
            let candidate = env(&format!("={resolved_device}")).unwrap_or_else(cwd);
            let chars: Vec<char> = candidate.chars().collect();
            let head: String = chars.iter().take(2).collect();
            if head.to_lowercase() != resolved_device.to_lowercase() && chars.get(2) == Some(&'\\') {
                format!("{resolved_device}\\")
            } else {
                candidate
            }
        };
        index -= 1;
        let chars: Vec<char> = path.chars().collect();
        let len = chars.len();
        let mut root_end = 0usize;
        let mut device = String::new();
        let mut is_absolute = false;
        let code = chars[0];
        if len == 1 {
            if is_separator(code) {
                root_end = 1;
                is_absolute = true;
            }
        } else if is_separator(code) {
            is_absolute = true;
            if is_separator(chars[1]) {
                // A UNC root: `\\server\share`.
                let mut j = 2;
                let mut last = j;
                while j < len && !is_separator(chars[j]) {
                    j += 1;
                }
                if j < len && j != last {
                    let first: String = chars[last..j].iter().collect();
                    last = j;
                    while j < len && is_separator(chars[j]) {
                        j += 1;
                    }
                    if j < len && j != last {
                        last = j;
                        while j < len && !is_separator(chars[j]) {
                            j += 1;
                        }
                        if j == len || j != last {
                            let share: String = chars[last..j].iter().collect();
                            device = format!("\\\\{first}\\{share}");
                            root_end = j;
                        }
                    }
                }
            } else {
                root_end = 1;
            }
        } else if code.is_ascii_alphabetic() && chars[1] == ':' {
            device = chars[..2].iter().collect();
            root_end = 2;
            if len > 2 && is_separator(chars[2]) {
                is_absolute = true;
                root_end = 3;
            }
        }
        if !device.is_empty() {
            if !resolved_device.is_empty() {
                if device.to_lowercase() != resolved_device.to_lowercase() {
                    continue;
                }
            } else {
                resolved_device = device;
            }
        }
        if resolved_absolute {
            if !resolved_device.is_empty() {
                break;
            }
        } else {
            let tail: String = chars[root_end..].iter().collect();
            resolved_tail = format!("{tail}\\{resolved_tail}");
            resolved_absolute = is_absolute;
            if is_absolute && !resolved_device.is_empty() {
                break;
            }
        }
    }
    let chars: Vec<char> = resolved_tail.chars().collect();
    let tail = normalize_string(&chars, !resolved_absolute, '\\', &is_separator);
    if resolved_absolute {
        format!("{resolved_device}\\{tail}")
    } else {
        let joined = format!("{resolved_device}{tail}");
        if joined.is_empty() {
            ".".into()
        } else {
            joined
        }
    }
}

/// `resolveWorkdir`: a relative model path joins the session directory with the platform separator.
fn resolve_workdir(model: Option<&str>, session_cwd: Option<&str>) -> Option<String> {
    let Some(model) = model else {
        return session_cwd.map(str::to_owned);
    };
    match session_cwd {
        Some(cwd) if !is_absolute(model) => Some(format!("{cwd}{}", std::path::MAIN_SEPARATOR)),
        _ => None,
    }
    .map(|prefix| format!("{prefix}{model}"))
    .or_else(|| Some(model.to_owned()))
}

/// `path.isAbsolute` of the host platform.
fn is_absolute(path: &str) -> bool {
    if cfg!(windows) {
        let bytes = path.as_bytes();
        bytes.first().is_some_and(|b| *b == b'/' || *b == b'\\')
            || (bytes.len() > 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && (bytes[2] == b'/' || bytes[2] == b'\\'))
    } else {
        path.starts_with('/')
    }
}

/// Shared state of one tool-bash fiber.
struct Shared {
    flavor: Flavor,
    ctx: Context,
    shell: Arc<ShellService>,
    shell_env: Arc<ShellEnvRegistry>,
    working_directory: WorkingDirectoryService,
    sandbox_policy: Option<Arc<SandboxPolicyService>>,
    background_enabled: bool,
    promote_on_timeout: bool,
    escalation_modes: Vec<&'static str>,
}

/// One registered variant of the tool (`bashTool(jobs)`).
pub(super) struct BashTool {
    shared: Arc<Shared>,
    jobs: Option<Arc<JobsService>>,
}

/// The advertised parameters of one variant (`bashTool(jobs)`'s `parameters`).
#[cfg(test)]
fn bash_params(background: bool, promote: bool, escalation_modes: &[&str]) -> Vec<Param> {
    shell_params(Flavor::Bash, background, promote, escalation_modes)
}

/// The advertised parameters of one flavor and variant.
fn shell_params(flavor: Flavor, background: bool, promote: bool, escalation_modes: &[&str]) -> Vec<Param> {
    let (example, command) = match flavor {
        Flavor::Bash => ("\"npm install\" → \"Install package dependencies\".", "The bash command to execute."),
        Flavor::Pwsh => ("\"Get-Process\" → \"List running processes\".", "The PowerShell command to execute."),
    };
    let mut params = vec![
        Param::new(
            "description",
            ParamType::String,
            format!(
                "Clear, concise description of what this command does in active voice, \
5-10 words (shown in the UI). Examples: \"ls\" → \"List files in current directory\"; \
\"git status\" → \"Show working tree status\"; {example}"
            ),
        )
        .required(),
        Param::new("command", ParamType::String, command).required(),
        Param::new(
            "timeoutMs",
            ParamType::Number,
            if promote {
                "Timeout in milliseconds. The executor applies its configured default and cap; on expiry the command moves to the background as a job instead of being killed."
            } else {
                "Timeout in milliseconds. The executor applies its configured default and cap, and kills the command on expiry."
            },
        ),
        Param::new(
            "workdir",
            ParamType::String,
            "Working directory for this command. Defaults to the session workspace; a relative path is resolved against it.",
        ),
    ];
    if background {
        params.push(Param::new(
            "run_in_background",
            ParamType::Boolean,
            "Run in the background and return a job id immediately (collect with job_output, stop with job_kill). No timeout applies.",
        ));
    }
    if !escalation_modes.is_empty() {
        params.push(
            Param::new("sandbox_permissions", ParamType::String, sandbox_permissions_description("command"))
                .one_of(escalation_modes.iter().map(|mode| json!(mode)).collect()),
        );
        params.push(Param::new(
            "justification",
            ParamType::String,
            "Required with sandbox_permissions: one sentence for the user explaining why this exact command needs the wider access. \
Use the language of the user’s current request.",
        ));
    }
    params
}

impl BashTool {
    fn promote(&self) -> bool {
        self.jobs.is_some() && self.shared.promote_on_timeout
    }

    fn params(&self) -> Vec<Param> {
        shell_params(self.shared.flavor, self.jobs.is_some(), self.promote(), &self.shared.escalation_modes)
    }

    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: self.shared.flavor.tool().into(),
            description: self.shared.flavor.description(!self.shared.escalation_modes.is_empty()),
            parameters: parameters_schema(&self.params()),
            defer_loading: false,
        }
    }

    fn start_job(
        &self,
        jobs: &JobsService,
        args: &BashArgs,
        call: &ToolInvocation,
        root: &str,
        spec: &ShellExecSpec,
    ) -> Result<StartedJob, ToolError> {
        let process: Slot = Arc::default();
        let stopped: Arc<Mutex<Option<String>>> = Arc::default();
        let failure: Arc<Mutex<Option<Rejection>>> = Arc::default();
        let shell = self.shared.shell.clone();
        let escalation_modes = self.shared.escalation_modes.clone();
        let (run_process, run_stopped, run_failure) = (process.clone(), stopped.clone(), failure.clone());
        let spec = spec.clone();
        let id = jobs.start(
            JobRequest {
                kind: wire(self.shared.flavor.tool()),
                label: wire(&args.command),
                owner: Some(wire(&call.agent.id())),
                tool_call: Some(ToolCall {
                    call_id: wire(&call.call_id),
                    root_call_id: wire(root),
                }),
                output_limit_bytes: None,
            },
            process_sources(&process),
            move |_producer| {
                // `processJob(start, outcome)`.
                let (controller, signal) = fresh_signal();
                let done = {
                    let controller = controller.clone();
                    let process = run_process.clone();
                    async move {
                        let started = shell
                            .0
                            .execute(ShellExecSpec {
                                signal: Some(signal),
                                ..spec
                            })
                            .await;
                        match started {
                            Ok(execution) => {
                                *process.lock().unwrap() = Some(execution.clone());
                                if controller.signal().aborted() {
                                    execution.kill();
                                }
                                execution.done().await;
                                Ok(process_outcome(&execution, &escalation_modes))
                            }
                            Err(error) => {
                                let killed = controller.signal().aborted();
                                if !killed {
                                    *run_failure.lock().unwrap() = Some(error.clone());
                                }
                                Ok(Outcome {
                                    status: if killed {
                                        TerminalStatus::Killed
                                    } else {
                                        TerminalStatus::Failed
                                    },
                                    detail: Some(wire(&rejection_message(&error))),
                                    exit_code: None,
                                    result: None,
                                })
                            }
                        }
                    }
                };
                let cancel_process = run_process.clone();
                Ok(Hooks {
                    done,
                    cancel: Arc::new(move |reason: Option<WireText>| {
                        let reason_text = reason.as_ref().map(text);
                        *run_stopped.lock().unwrap() = reason_text.clone();
                        if controller.signal().aborted() {
                            return Ok(());
                        }
                        controller.abort(AbortReason::Other(
                            reason_text.unwrap_or_else(|| "AbortError: This operation was aborted".into()),
                        ));
                        if let Some(process) = cancel_process.lock().unwrap().clone() {
                            process.kill();
                        }
                        Ok(())
                    }),
                })
            },
        )?;
        Ok(StartedJob {
            id,
            process,
            stopped,
            failure,
        })
    }

    async fn wait_on_job(
        &self,
        jobs: &JobsService,
        attached: StartedJob,
        call: &ToolInvocation,
        exec_signal: &AbortSignal,
        spec: &ShellExecSpec,
    ) -> Result<ToolOutcome, ToolError> {
        let owner = call.agent.id();
        let owner = Some(owner.as_str());
        let timeout_ms = spec.timeout_ms;
        let job_id = attached.id.as_str();
        let stop = |reason: &'static str| async move {
            jobs.kill(job_id, owner, Some(reason))?;
            let settled = jobs.wait(job_id, timeout_ms, owner, None).await?;
            if !matches!(settled["status"].as_str(), Some("running" | "stopping")) {
                jobs.remove(job_id, owner)?;
            }
            Ok::<Value, ToolError>(settled)
        };
        let view = match jobs
            .wait(&attached.id, timeout_ms, owner, Some(call.signal.clone()))
            .await
        {
            Ok(view) => view,
            Err(_) => {
                stop("tool call aborted").await?;
                return Err(ToolError::aborted());
            }
        };
        let running = matches!(view["status"].as_str(), Some("running" | "stopping"));
        let process = attached.process.lock().unwrap().clone();
        if running && process.is_none() {
            stop("timed out during preparation").await?;
            let value = Foreground {
                cwd: spec.workdir.clone(),
                exit_code: None,
                signal: None,
                timed_out: true,
                aborted: false,
                timeout_ms,
                stdout: CollectedOutput::default(),
                stderr: CollectedOutput::default(),
                sandbox: spec.sandbox_policy.as_ref().map(|policy| ShellSandboxInfo {
                    mode: policy.mode,
                    denied: false,
                    enforcement: None,
                    runner_failed: None,
                }),
                stopped: None,
            };
            return Ok(self.foreground(value));
        }
        if running {
            let read = jobs.read(&attached.id, owner)?;
            let chunks = read["chunks"].as_array().cloned().unwrap_or_default();
            let spill_paths: Vec<String> = read["job"]["output"]["spillPaths"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|path| path.as_str().map(str::to_owned))
                .collect();
            let sandbox = process.as_ref().and_then(ShellExecution::sandbox);
            let output = render_job_read(
                &ring_delta(&chunks),
                read["lossy"].as_bool().unwrap_or(false),
                &spill_paths,
                sandbox.as_ref(),
                &self.shared.escalation_modes,
            );
            return Ok(text_outcome(
                render_promoted(&attached.id, timeout_ms, &output),
                Some(json!({"cwd": spec.workdir})),
                json!({"kind": "promoted", "cwd": spec.workdir, "jobId": attached.id,
                       "timeoutMs": js_value(timeout_ms), "output": output}),
            ));
        }
        jobs.remove(&attached.id, owner)?;
        let Some(process) = process else {
            let failure = attached.failure.lock().unwrap().clone();
            return Err(match failure {
                None => ToolError::plain(view["detail"].as_str().unwrap_or("undefined")),
                Some(failure) => launch_failure(&failure, exec_signal, self.shared.flavor.tool()),
            });
        };
        let result = process
            .result()
            .await
            .map_err(|error| launch_failure(&error, exec_signal, self.shared.flavor.tool()))?;
        let stopped = attached.stopped.lock().unwrap().clone();
        Ok(self.foreground(Foreground::of(result, &spec.workdir, stopped)))
    }

    fn foreground(&self, value: Foreground) -> ToolOutcome {
        text_outcome(
            render_result(&value, &self.shared.escalation_modes),
            Some(json!({"cwd": value.cwd})),
            value.canonical(),
        )
    }

    /// `root` is `exec.rootCallId`: the model-requested call owning a nested
    /// (program) call, or the call itself.
    async fn run(&self, call: ToolInvocation, root: String) -> Result<ToolOutcome, ToolError> {
        let shared = &self.shared;
        let arguments = parse_arguments(&call.arguments);
        let violations = validate_args(&self.params(), &arguments);
        if !violations.is_empty() {
            return Err(ToolError::args(&violations));
        }
        let args = BashArgs::from(&arguments);
        let flavor = shared.flavor;
        let agent: AgentRef = call.agent.clone();
        let advertised = Advertised {
            escalation: !shared.escalation_modes.is_empty(),
            background: shared.background_enabled,
        };
        if flavor == Flavor::Pwsh {
            validate_pwsh_args(&args, advertised)?;
        }
        let standing: Option<SandboxExecutionPolicy> = match &shared.sandbox_policy {
            None => None,
            Some(policy) => Some(policy.resolve(Some(&agent), None).map_err(sandbox_error)?),
        };
        if flavor == Flavor::Bash {
            validate_bash_args(&args, standing.as_ref().map(|policy| policy.mode.as_str()), advertised)?;
        }
        let exec_signal = AbortSignal::from_registry(&call.signal, "AbortError: This operation was aborted");
        // `approveEscalation` runs only when the model asked for a mode; the
        // standing policy exists whenever escalation is advertised.
        let approved = match (&args.sandbox_permissions, &standing) {
            (Some(mode), Some(policy)) => Some(
                approve_escalation(
                    EscalationRequest {
                        requested_mode: mode.clone(),
                        justification: args.justification.clone().unwrap_or_default(),
                        effective_mode: policy.mode,
                        subject: "command".into(),
                    },
                    EscalationApproval {
                        approver: shared.ctx.get::<ApprovalService>("approval"),
                        agent: Some(agent.clone()),
                        call_id: call.call_id.clone(),
                        tool_name: flavor.tool().into(),
                        signal: Some(call.signal.clone()),
                    },
                )
                .await
                .map_err(|failure| match failure {
                    EscalationFailure::Refused(error) => sandbox_error(error),
                    EscalationFailure::Aborted => ToolError::aborted(),
                    EscalationFailure::Approval(message) => ToolError::plain(message),
                })?,
            ),
            _ => None,
        };
        let policy = match approved {
            None => standing,
            Some(mode) => standing.map(|policy| SandboxExecutionPolicy { mode, ..policy }),
        };
        let cwd = shared
            .working_directory
            .ensure(&agent, Some(call.signal.clone()))
            .await
            .map_err(ToolError::plain)?;
        let workdir = match (flavor, args.workdir.as_deref()) {
            (Flavor::Pwsh, Some(model)) if !is_absolute(model) => Some(resolve_path(&cwd, model)),
            _ => resolve_workdir(args.workdir.as_deref(), Some(&cwd)),
        };
        let dsh_env = shared
            .shell_env
            .collect(&ShellEnvExecution {
                agent: Some(agent.clone()),
                call_id: call.call_id.clone(),
                name: call.name.clone(),
            })
            .map_err(|error| ToolError::harness("ShellEnvError", error.code, error.message))?;
        let request = ShellExecRequest {
            command: args.command.clone(),
            workdir,
            timeout_ms: args.timeout_ms,
            dsh_env: Some(dsh_env),
            sandbox_policy: policy,
            ..ShellExecRequest::default()
        };
        let resolve = |request: ShellExecRequest| {
            shared
                .shell
                .0
                .resolve(request)
                .map_err(|error| tool_error(&error))
        };
        if args.run_in_background == Some(true) {
            let Some(jobs) = &self.jobs else {
                return Err(ToolError::harness(
                    "ToolContextUnavailableError",
                    TOOL_CONTEXT_UNAVAILABLE,
                    "background jobs unavailable: load @deepseek-ai/dsh-jobs and @deepseek-ai/dsh-tool-jobs",
                ));
            };
            // `exec.signal.throwIfAborted()`: the caller's own signal, not the bridged copy.
            if exec_signal.aborted() || *call.signal.borrow() {
                return Err(ToolError::aborted());
            }
            let spec = resolve(ShellExecRequest {
                on_expiry: Some(Expiry::None),
                ..request
            })?;
            let started = self.start_job(jobs, &args, &call, &root, &spec)?;
            return Ok(text_outcome(
                format!("started background job {}", started.id),
                Some(json!({"cwd": spec.workdir})),
                json!({"kind": "background", "jobId": started.id, "cwd": spec.workdir}),
            ));
        }
        if let (Some(jobs), true) = (&self.jobs, self.promote()) {
            let spec = resolve(ShellExecRequest {
                on_expiry: Some(Expiry::None),
                ..request.clone()
            })?;
            match self.start_job(jobs, &args, &call, &root, &spec) {
                Ok(attached) => return self.wait_on_job(jobs, attached, &call, &exec_signal, &spec).await,
                Err(error) => shared.ctx.warn(format!(
                    "{}: job registration refused, running in the foreground with the timeout kill instead: Error: {}",
                    flavor.tool(),
                    error.message
                )),
            }
        }
        let spec = resolve(ShellExecRequest {
            signal: Some(exec_signal.clone()),
            ..request
        })?;
        let execution = shared
            .shell
            .0
            .execute(spec.clone())
            .await
            .map_err(|error| launch_failure(&error, &exec_signal, flavor.tool()))?;
        let result = execution
            .result()
            .await
            .map_err(|error| launch_failure(&error, &exec_signal, flavor.tool()))?;
        if result.aborted {
            return Err(ToolError::aborted());
        }
        Ok(self.foreground(Foreground::of(result, &spec.workdir, None)))
    }
}

impl BashTool {
    fn invoke(&self, call: ToolInvocation, root: String) -> BoxFuture<'static, ToolOutcome> {
        let tool = BashTool {
            shared: self.shared.clone(),
            jobs: self.jobs.clone(),
        };
        let caller = call.signal.clone();
        Box::pin(async move {
            tool.run(call, root)
                .await
                .unwrap_or_else(|error| error.after_body(*caller.borrow()).outcome())
        })
    }
}

impl ToolHandler for BashTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("bash")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let root = call.call_id.clone();
        self.invoke(call, root)
    }
    /// A nested (program) call reports its root call on the job.
    fn execute_in(&self, call: ToolInvocation, scope: ToolScope) -> BoxFuture<'static, ToolOutcome> {
        let root = scope.exec.root_call_id.clone();
        self.invoke(call, root)
    }
}

fn register(shared: &Arc<Shared>, ctx: &Context, jobs: Option<Arc<JobsService>>) -> Result<Effect, String> {
    let tools = shared.ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    let tool = Arc::new(BashTool {
        shared: shared.clone(),
        jobs,
    });
    tools.register(ctx, tool.definition(), Some(tool))
}

/// The `ctx.inject(['jobs'], …)` child: the job-backed variant while `jobs` is present.
struct JobBacked {
    shared: Arc<Shared>,
    foreground_only: Arc<Mutex<Option<Effect>>>,
}

impl Plugin for JobBacked {
    fn name(&self) -> &str {
        match self.shared.flavor {
            Flavor::Bash => "@deepseek-ai/dsh-tool-bash:jobs",
            Flavor::Pwsh => "@deepseek-ai/dsh-tool-pwsh:jobs",
        }
    }
    fn inject(&self) -> Inject {
        Inject::required(&["jobs"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        if let Some(effect) = self.foreground_only.lock().unwrap().take() {
            effect.dispose();
        }
        let jobs = ctx.get::<JobsService>("jobs").ok_or("the jobs service is unavailable")?;
        // Both registrations belong to the plugin's own fiber; the child only
        // owns the switch back (`jobCtx.effect(() => () => { unregister(); … })`).
        let job_backed = register(&self.shared, &self.shared.ctx, Some(jobs))?;
        let shared = self.shared.clone();
        let foreground_only = self.foreground_only.clone();
        ctx.effect(move || {
            // Release the name first, then restore the foreground-only variant.
            job_backed.dispose();
            if shared.ctx.fiber().state() == FiberState::Active {
                match register(&shared, &shared.ctx, None) {
                    Ok(effect) => *foreground_only.lock().unwrap() = Some(effect),
                    Err(error) => shared.ctx.warn(format!(
                        "tool-{}: restoring the foreground-only tool failed: {error}",
                        shared.flavor.tool()
                    )),
                }
            }
        })?;
        Ok(())
    }
}

fn config_bool(config: &Value, key: &str) -> Result<bool, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(true),
        Some(Value::Bool(value)) => Ok(*value),
        Some(other) => Err(format!("expected boolean at {key} but got {other}")),
    }
}

struct ToolBash(Flavor);

impl Plugin for ToolBash {
    fn name(&self) -> &str {
        self.0.package()
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "shell", "systemPrompt", "shellEnv", "workingDirectory"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let background_enabled = config_bool(&config, "enableRunInBackground")?;
        let promote_on_timeout = config_bool(&config, "promoteOnTimeout")? && background_enabled;
        let shell = ctx.get::<ShellService>("shell").ok_or("the shell service is unavailable")?;
        let default_mode = shell.0.sandbox_mode();
        let sandbox_policy = match default_mode {
            None => None,
            Some(_) => Some(ctx.get::<SandboxPolicyService>("sandboxPolicy").ok_or(format!(
                "tool-{}: the mounted bash executor confines but ctx.sandboxPolicy is missing",
                self.0.tool()
            ))?),
        };
        let shared = Arc::new(Shared {
            flavor: self.0,
            ctx: ctx.clone(),
            shell,
            shell_env: ctx
                .get::<ShellEnvRegistry>("shellEnv")
                .ok_or("the shellEnv service is unavailable")?,
            working_directory: working_directory(ctx)
                .ok_or("the workingDirectory service is unavailable")?,
            sandbox_policy,
            background_enabled,
            promote_on_timeout,
            escalation_modes: if default_mode.is_none() {
                Vec::new()
            } else {
                escalation_targets()
            },
        });
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let (section, order, text) = self.0.section();
        prompt.section(
            ctx,
            PromptSection {
                name: section.into(),
                order: crate::plugins::core::section_order(order)?,
                text: Text::Static(text.into()),
                interpolate: false,
            },
        )?;
        if !background_enabled {
            register(&shared, ctx, None)?;
            return Ok(());
        }
        let foreground_only = Arc::new(Mutex::new(if ctx.has("jobs") {
            None
        } else {
            Some(register(&shared, ctx, None)?)
        }));
        ctx.plugin(
            Arc::new(JobBacked {
                shared,
                foreground_only,
            }),
            Value::Null,
            Default::default(),
        )?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        PACKAGE => Some(Arc::new(ToolBash(Flavor::Bash))),
        PWSH_PACKAGE => Some(Arc::new(ToolBash(Flavor::Pwsh))),
        _ => None,
    }
}

#[cfg(all(test, unix))]
#[path = "tool_bash_tests.rs"]
pub(super) mod flow_tests;

#[cfg(test)]
mod tests {
    // packages/shell/tool-bash/tests/render.spec.ts and the argument rules of tools.spec.ts
    use super::*;
    use crate::plugins::permissions::SandboxMode;

    fn output(text: &str) -> CollectedOutput {
        CollectedOutput {
            text: text.into(),
            truncated: false,
            spill_path: None,
        }
    }

    fn result(stdout: &str, stderr: &str, exit_code: Option<i64>, signal: Option<&str>) -> Foreground {
        Foreground {
            cwd: "/w".into(),
            exit_code,
            signal: signal.map(str::to_owned),
            timed_out: false,
            aborted: false,
            timeout_ms: 1000.0,
            stdout: output(stdout),
            stderr: output(stderr),
            sandbox: None,
            stopped: None,
        }
    }

    /// shell5: a Windows Job exit past `i32::MAX` (`0xC0000005`) keeps its
    /// unsigned value in the rendering and the canonical value.
    #[test]
    fn an_unsigned_windows_exit_code_survives_end_to_end() {
        let crashed = result("", "", Some(3_221_225_477), None);
        assert_eq!(render_result(&crashed, &[]), "(no output)\n[exit code: 3221225477]");
        assert_eq!(crashed.canonical()["exitCode"], serde_json::json!(3_221_225_477_i64));
    }

    #[test]
    fn renders_markers_in_the_original_order() {
        assert_eq!(render_result(&result("hi\n", "", Some(0), None), &[]), "hi\n");
        assert_eq!(render_result(&result("", "", Some(0), None), &[]), "(no output)");
        assert_eq!(render_result(&result("out", "err", Some(2), None), &[]), "out\n[stderr]\nerr\n[exit code: 2]");
        let mut timed = result("x", "", None, Some("SIGTERM"));
        timed.timed_out = true;
        timed.stopped = Some("tool call aborted".into());
        assert_eq!(
            render_result(&timed, &[]),
            "x\n[timed out after 1000ms]\n[stopped: tool call aborted]\n[killed by signal: SIGTERM]"
        );
        let mut truncated = result("tail", "", Some(0), None);
        truncated.stdout.truncated = true;
        assert_eq!(render_result(&truncated, &[]), "tail\n[output truncated; full output: (unavailable)]");
        truncated.stdout.spill_path = Some("/s.log".into());
        assert_eq!(render_result(&truncated, &[]), "tail\n[output truncated; full output: /s.log]");
        let mut denied = result("", "", Some(1), None);
        denied.sandbox = Some(ShellSandboxInfo {
            mode: SandboxMode::ReadOnly,
            denied: true,
            enforcement: None,
            runner_failed: None,
        });
        assert_eq!(
            render_result(&denied, &escalation_targets()),
            format!(
                "(no output)\n[sandbox: file access denied under read-only mode]\n{}\n[exit code: 1]",
                escalation_hint_marker("command")
            )
        );
    }

    #[test]
    fn renders_promoted_and_job_reads() {
        assert_eq!(
            render_promoted("bash-1", 500.0, "partial"),
            "partial\n[still running after 500ms; moved to background job bash-1]"
        );
        assert_eq!(render_promoted("bash-1", 500.0, ""), "[still running after 500ms; moved to background job bash-1]");
        assert_eq!(
            render_job_read("abc", true, &[], None, &[]),
            "abc\n[some output was dropped from memory; full output: (unavailable)]"
        );
        assert_eq!(
            render_job_read("", true, &["/a".into(), "/b".into()], None, &[]),
            "[some output was dropped from memory; full output: /a, /b]"
        );
        assert_eq!(
            ring_delta(&[
                json!({"at": 0, "text": "a", "channel": "stdout"}),
                json!({"at": 0, "text": "e", "channel": "stderr"}),
                json!({"at": 1, "text": "b", "channel": "stdout"}),
            ]),
            "ab\n[stderr]\ne"
        );
    }

    #[test]
    fn validates_bash_arguments_with_the_original_messages() {
        let advertised = Advertised {
            escalation: false,
            background: true,
        };
        let args = |command: &str, description: &str| BashArgs {
            command: command.into(),
            description: description.into(),
            ..BashArgs::default()
        };
        let message = |args: &BashArgs| validate_bash_args(args, None, advertised).unwrap_err().message;
        assert_eq!(message(&args(" ", "d")), "invalid arguments: invalid command: expected a non-empty string");
        assert_eq!(message(&args("ls", "")), "invalid arguments: invalid description: expected a non-empty string");
        let mut negative = args("ls", "d");
        negative.timeout_ms = Some(-5.0);
        assert_eq!(message(&negative), "invalid arguments: invalid timeoutMs: expected a positive number, got -5");
        let mut escalate = args("ls", "d");
        escalate.sandbox_permissions = Some("workspace-write".into());
        assert_eq!(
            message(&escalate),
            "invalid arguments: sandbox_permissions and justification are not available in this composition (no sandboxing executor to escalate)"
        );
        let mut background = args("ls", "d");
        background.run_in_background = Some(true);
        assert_eq!(
            validate_bash_args(&background, None, Advertised { escalation: false, background: false }).unwrap_err().message,
            "invalid arguments: run_in_background is disabled for this deployment (enableRunInBackground: false)"
        );
        let mut blank = args("ls", "d");
        blank.justification = Some("  ".into());
        assert!(validate_bash_args(&blank, None, advertised).is_ok());
    }

    #[test]
    fn resolves_relative_workdirs_against_the_session_directory() {
        assert_eq!(resolve_workdir(None, Some("/w")), Some("/w".into()));
        assert_eq!(resolve_workdir(Some("/abs"), Some("/w")), Some("/abs".into()));
        #[cfg(unix)]
        assert_eq!(resolve_workdir(Some("sub/dir"), Some("/w")), Some("/w/sub/dir".into()));
        assert_eq!(resolve_workdir(Some("sub"), None), Some("sub".into()));
    }

    #[test]
    fn advertises_the_captured_description_and_schema() {
        // The captured composition mounts a sandboxing executor: escalation is advertised.
        let catalog = &crate::plugins::captured::CATALOG["tools"]["bash"];
        assert_eq!(catalog["description"].as_str().unwrap(), bash_description());
        assert_eq!(
            parameters_schema(&bash_params(true, true, &escalation_targets())),
            catalog["parameters"]
        );
        let local = parameters_schema(&bash_params(true, true, &[]));
        assert!(local["properties"].get("sandbox_permissions").is_none());
        let foreground = parameters_schema(&bash_params(false, false, &[]));
        assert!(foreground["properties"].get("run_in_background").is_none());
        assert_eq!(
            foreground["properties"]["timeoutMs"]["description"],
            "Timeout in milliseconds. The executor applies its configured default and cap, and kills the command on expiry."
        );
    }

    /// Expected values: `path.win32.resolve` / `path.posix.resolve` under Node 26
    /// with `process.cwd()` = the check crate (core-shell/node-resolve.mjs).
    #[test]
    fn resolves_paths_exactly_like_node() {
        let cwd = || "/Volumes/Backup/dsh-rust-port-checks/core-shell".to_owned();
        let no_env = |_: &str| None;
        assert_eq!(win32_resolve(&["C:\\Users\\me", "sub\\dir"], &cwd, &no_env), "C:\\Users\\me\\sub\\dir");
        assert_eq!(win32_resolve(&["C:\\Users\\me", "..\\..\\x"], &cwd, &no_env), "C:\\x");
        assert_eq!(win32_resolve(&["\\\\server\\share\\proj", "logs"], &cwd, &no_env), "\\\\server\\share\\proj\\logs");
        assert_eq!(win32_resolve(&["\\\\server\\share", "..\\up"], &cwd, &no_env), "\\\\server\\share\\up");
        assert_eq!(win32_resolve(&["C:\\work", "D:logs"], &cwd, &no_env), "D:\\Volumes\\Backup\\dsh-rust-port-checks\\core-shell\\logs");
        assert_eq!(win32_resolve(&["C:\\work", "C:logs"], &cwd, &no_env), "C:\\work\\logs");
        assert_eq!(win32_resolve(&["C:\\work", "\\rooted"], &cwd, &no_env), "C:\\rooted");
        assert_eq!(win32_resolve(&["C:\\work", "a/./b//c/"], &cwd, &no_env), "C:\\work\\a\\b\\c");
        assert_eq!(win32_resolve(&["\\\\server\\share\\a", "\\\\other\\s2\\b"], &cwd, &no_env), "\\\\other\\s2\\b");
        assert_eq!(win32_resolve(&["C:\\", ".."], &cwd, &no_env), "C:\\");
        assert_eq!(posix_resolve(&["/s/one", "a/../b/./c"], &cwd), "/s/one/b/c");
        assert_eq!(posix_resolve(&["/w", "/abs/x/.."], &cwd), "/abs");
        assert_eq!(posix_resolve(&["/", "../.."], &cwd), "/");
        assert_eq!(posix_resolve(&["/a/b", "../../../c/"], &cwd), "/c");
        // A per-drive `=D:` entry names that drive's current directory.
        let drive_env = |name: &str| (name == "=D:").then(|| "D:\\data".to_owned());
        assert_eq!(win32_resolve(&["C:\\work", "D:logs"], &cwd, &drive_env), "D:\\data\\logs");
    }

    #[test]
    fn mirrors_the_pwsh_surface() {
        // packages/shell/tool-pwsh/tests/{tools,background}.spec.ts
        let advertised = Advertised {
            escalation: false,
            background: false,
        };
        let args = BashArgs {
            command: "Write-Output hi".into(),
            description: "say hi".into(),
            timeout_ms: Some(-5.0),
            ..BashArgs::default()
        };
        assert_eq!(
            validate_pwsh_args(&args, advertised).unwrap_err().message,
            "invalid arguments: invalid timeoutMs: expected a positive number, got -5"
        );
        let background = BashArgs {
            timeout_ms: None,
            run_in_background: Some(true),
            ..args
        };
        assert_eq!(
            validate_pwsh_args(&background, advertised).unwrap_err().message,
            "invalid arguments: run_in_background is disabled for this deployment (enableRunInBackground: false)"
        );
        let failure = launch_failure(
            &Rejection::Error(ErrorValue {
                name: "Error".into(),
                message: "spawn pwsh EACCES".into(),
                code: Some("EACCES".into()),
                ..ErrorValue::default()
            }),
            &AbortSignal::never(),
            Flavor::Pwsh.tool(),
        );
        assert_eq!(failure.outcome().content[0]["text"], "Error: cannot start \"pwsh\": spawn pwsh EACCES");
        assert_eq!(failure.info, Some(("SubprocessError".into(), "SUBPROCESS_SPAWN_FAILED".into())));
        let unavailable = tool_error(&ErrorValue::coded("SandboxUnavailableError", "no backend", "SANDBOX_UNAVAILABLE"));
        assert_eq!(unavailable.info, Some(("SandboxUnavailableError".into(), "SANDBOX_UNAVAILABLE".into())));
        assert_eq!(tool_error(&ErrorValue::coded("Error", "spawn x ENOENT", "ENOENT")).info, None);
        #[cfg(unix)]
        {
            assert_eq!(resolve_path("/sessions/s1", "a/../b/./c"), "/sessions/s1/b/c");
            assert_eq!(resolve_path("/w", "/abs/x/.."), "/abs");
        }
        let schema = parameters_schema(&shell_params(Flavor::Pwsh, true, true, &[]));
        assert_eq!(schema["properties"]["command"]["description"], "The PowerShell command to execute.");
        assert!(schema["properties"]["description"]["description"]
            .as_str()
            .unwrap()
            .ends_with("\"Get-Process\" → \"List running processes\"."));
        assert!(pwsh_description(false).starts_with("Execute a PowerShell command (`pwsh -Command`)"));
        assert!(pwsh_description(true).contains(" Under the Windows sandbox, read-only pwsh runs"));
        assert!(pwsh_description(false).contains("native Windows form (`C:\\...`)"));
    }
}
