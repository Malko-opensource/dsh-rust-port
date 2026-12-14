//! Port of `@deepseek-ai/dsh-tool-terminal` (`packages/experimental/tool-terminal`): six model-facing persistent
//! terminal tools over the `terminals` service. Owner identity is the calling agent; background sends run as generic
//! `pty-send` jobs.
//!
//! Seams, until their owners publish them: [`Terminals`] mirrors the parts of `TerminalSessionService`
//! (packages/terminal/terminal) these tools call, and [`BackgroundJobs`] is `ctx.jobs.start`; [`LocalJobs`] implements
//! it directly. Every result text passes `finalizeContent` (`boundTerminalText` at `maxResultBytes`), errors included.
pub mod render;
pub mod service;

use crate::job_output_pump::{OutputSource, SourceRead};
use crate::local_jobs::{Hooks, JobRequest, LocalJobs, Outcome, TerminalStatus, ToolCall};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolExecution, ToolHandler, ToolInvocation, ToolOutcome,
};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use crate::wire::WireText;
use render::{ReadResult, SendResult, SessionSnapshot, SessionStatus};
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};

/// Cordis plugin name.
pub const NAME: &str = "tool-terminal";
pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-terminal";
/// Required services (`inject`).
pub const INJECT: [&str; 4] = ["terminals", "tools", "systemPrompt", "workingDirectory"];
/// Default cap for one complete model-facing terminal result.
pub const DEFAULT_MAX_RESULT_BYTES: usize = 256 * 1024;
/// Smallest cap that preserves registry-issued PTY and job ids in creation acknowledgements.
pub const MIN_MAX_RESULT_BYTES: usize = 64;
/// The six tool names, in registration order.
pub const TOOL_NAMES: [&str; 6] = [
    "terminal_open",
    "terminal_send",
    "terminal_read",
    "terminal_signal",
    "terminal_close",
    "terminal_list",
];
/// The `tool:pty` system prompt section, at `SECTION_ORDERS.TOOL_PTY`.
pub const PROMPT_SECTION: &str = "tool:pty";
pub const PROMPT_TEXT: &str = "Use a terminal session only when work needs persistent terminal state or interactive stdin; prefer shell/read/write/edit for bounded one-shot operations. Track every terminal session id and close sessions that no longer matter. An inferred_idle or timeout result does not prove the foreground command exited.";
/// The section's `retirement` text. Known gap: the port's `PromptSection` has no retirement slot yet.
pub const PROMPT_RETIREMENT: &str =
    "The pty tool is no longer available. Its guidance no longer applies.";
const SIGNALS: [&str; 5] = ["SIGINT", "SIGTERM", "SIGKILL", "SIGTSTP", "SIGHUP"];

/// Model-facing terminal tool configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Expose `run_in_background` and accept background sends.
    pub enable_run_in_background: bool,
    /// Maximum UTF-8 bytes in one complete terminal or task-output result.
    pub max_result_bytes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enable_run_in_background: true,
            max_result_bytes: DEFAULT_MAX_RESULT_BYTES,
        }
    }
}

impl Config {
    /// `apply(ctx, config)`'s reading and check: absent keys take their defaults; `maxResultBytes` must be a safe
    /// integer of at least 64 (a numeric string is not a number here). `enableRunInBackground` is read as
    /// `config.enableRunInBackground ?? true`, so any present value other than `true` behaves as the original's
    /// truthiness tests do: only `true` enables a background send, and the schema advertises it for any non-nullish value.
    pub fn from_value(config: &Value) -> Result<Self, String> {
        let enable = match config.get("enableRunInBackground") {
            None | Some(Value::Null) => true,
            Some(value) => truthy(value),
        };
        let max = match config.get("maxResultBytes") {
            None | Some(Value::Null) => DEFAULT_MAX_RESULT_BYTES as f64,
            Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
            Some(_) => f64::NAN,
        };
        let safe = max.is_finite() && max.trunc() == max && max.abs() <= 9_007_199_254_740_991.0;
        if !safe || max < MIN_MAX_RESULT_BYTES as f64 {
            return Err(format!(
                "tool-terminal: maxResultBytes must be a safe integer of at least {MIN_MAX_RESULT_BYTES}"
            ));
        }
        Ok(Self {
            enable_run_in_background: enable,
            max_result_bytes: if max > usize::MAX as f64 {
                usize::MAX
            } else {
                max as usize
            },
        })
    }
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// A thrown failure: its `name` (for `String(error)`) and `message` (for `toolErrorResult`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub name: String,
    pub message: String,
    /// The `HarnessError` code (`TerminalError.code`), which `toolErrorResult` reports with the name.
    pub code: Option<String>,
}

impl Failure {
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            code: None,
        }
    }

    /// `String(error)` (`Error.prototype.toString`).
    pub fn to_js_string(&self) -> String {
        match (self.name.is_empty(), self.message.is_empty()) {
            (true, _) => self.message.clone(),
            (false, true) => self.name.clone(),
            (false, false) => format!("{}: {}", self.name, self.message),
        }
    }
}

/// `TerminalSpawnRequest` as the tool builds it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnRequest {
    pub r#type: String,
    pub name: Option<String>,
    pub cwd: String,
}

/// `TerminalSpawnResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnResult {
    pub snapshot: SessionSnapshot,
    pub motd: String,
}

/// `TerminalSendRequest`.
#[derive(Clone)]
pub struct SendRequest {
    pub text: String,
    pub submit: bool,
    pub signal: Option<Signal>,
}

/// `TerminalReadRequest`: present arguments only, as the model gave them.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadRequest {
    pub offset: Option<f64>,
    pub count: Option<f64>,
}

/// `TerminalSendOperation`: the live send.
pub trait SendOperation: Send + Sync {
    /// Resolves after readiness, timeout, cancellation, or top-level process exit.
    fn done(&self) -> BoxFuture<'static, Result<SendResult, Failure>>;
    /// Output produced since the prior call, and whether unread output was dropped.
    fn read_output(&self) -> (String, bool);
    /// Request `SIGINT`; false after the operation settled.
    fn cancel(&self) -> bool;
}

/// The `terminals` service calls these tools make (`TerminalSessionService`).
pub trait Terminals: Send + Sync {
    fn spawn(
        &self,
        owner: &AgentRef,
        request: SpawnRequest,
        signal: Signal,
    ) -> BoxFuture<'static, Result<SpawnResult, Failure>>;
    fn start_send(
        &self,
        owner: &AgentRef,
        id: &str,
        request: SendRequest,
    ) -> Result<Arc<dyn SendOperation>, Failure>;
    fn read(&self, owner: &AgentRef, id: &str, request: ReadRequest)
        -> Result<ReadResult, Failure>;
    /// Signal the verified foreground process group; resolves with its id.
    fn signal(
        &self,
        owner: &AgentRef,
        id: &str,
        signal: &str,
    ) -> BoxFuture<'static, Result<i64, Failure>>;
    /// Close one session; false when it was already closing.
    fn kill(&self, owner: &AgentRef, id: &str) -> BoxFuture<'static, Result<bool, Failure>>;
    fn list(&self, owner: &AgentRef) -> Vec<SessionSnapshot>;
}

/// The settled job a background send reports (`{ status, detail }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobOutcome {
    pub status: &'static str,
    pub detail: String,
}

/// The producer hooks `run` returns.
pub struct JobHooks {
    pub cancel: Arc<dyn Fn() + Send + Sync>,
    pub done: BoxFuture<'static, JobOutcome>,
}

/// The output source of a background send (`sendSource`): reads deliver what arrived since the previous read, and
/// the offset counts delivered UTF-8 bytes; before the send starts a read delivers nothing.
#[derive(Clone, Default)]
pub struct SendSource(Arc<Mutex<Option<Arc<dyn SendOperation>>>>);

impl SendSource {
    /// `read(fromByte)`: `(text, nextOffset)`; never lossy.
    pub fn read(&self, from_byte: u64) -> (String, u64) {
        let live = self.0.lock().unwrap().clone();
        let Some(live) = live else {
            return (String::new(), from_byte);
        };
        let (delta, truncated) = live.read_output();
        let text = render::render_send_read(&delta, truncated);
        let next = from_byte + text.len() as u64;
        (text, next)
    }

    fn bind(&self, operation: Arc<dyn SendOperation>) {
        *self.0.lock().unwrap() = Some(operation);
    }
}

/// `JobSpec` of a background send.
pub struct JobSpec {
    pub kind: String,
    pub label: String,
    pub call_id: String,
    pub root_call_id: String,
    pub owner: String,
    pub output_limit_bytes: usize,
    pub source: SendSource,
    pub run: Box<dyn FnOnce() -> Result<JobHooks, Failure> + Send>,
}

/// `ctx.jobs.start`: registers the job and returns its id, or the start failure's message.
pub trait BackgroundJobs: Send + Sync {
    fn start(&self, spec: JobSpec) -> Result<String, String>;
}

impl BackgroundJobs for Arc<LocalJobs> {
    fn start(&self, spec: JobSpec) -> Result<String, String> {
        let wire = |text: &str| WireText(text.encode_utf16().collect());
        let source = spec.source.clone();
        let request = JobRequest {
            kind: wire(&spec.kind),
            label: wire(&spec.label),
            owner: Some(wire(&spec.owner)),
            tool_call: Some(ToolCall {
                call_id: wire(&spec.call_id),
                root_call_id: wire(&spec.root_call_id),
            }),
            output_limit_bytes: Some(spec.output_limit_bytes as u64),
        };
        let output = OutputSource::new(None, move |from| {
            let (text, next_offset) = source.read(from);
            Ok(SourceRead {
                text: WireText(text.encode_utf16().collect()),
                next_offset,
                lossy: false,
                spill_path: None,
            })
        });
        let run = spec.run;
        LocalJobs::start(self, request, vec![output], move |_producer| {
            let hooks = run().map_err(|failure| wire(&failure.message))?;
            let cancel = hooks.cancel;
            let done = hooks.done;
            Ok(Hooks {
                cancel: Arc::new(move |_reason: Option<WireText>| {
                    cancel();
                    Ok(())
                }),
                done: async move {
                    let outcome = done.await;
                    let status = match outcome.status {
                        "killed" => TerminalStatus::Killed,
                        "failed" => TerminalStatus::Failed,
                        _ => TerminalStatus::Completed,
                    };
                    Ok(Outcome {
                        status,
                        detail: Some(WireText(outcome.detail.encode_utf16().collect())),
                        exit_code: None,
                        result: None,
                    })
                },
            })
        })
        .map(|id| String::from_utf16_lossy(&id.0))
        .map_err(|error| error.message)
    }
}

/// The working directory read `terminal_open` needs (`ctx.workingDirectory.ensure`).
pub trait WorkingDirectory: Send + Sync {
    fn ensure(
        &self,
        owner: &AgentRef,
        signal: Signal,
    ) -> BoxFuture<'static, Result<String, Failure>>;
}

fn param(kind: &str, description: &str) -> Value {
    json!({ "type": kind, "description": description })
}

fn object(properties: Vec<(&str, Value)>, required: &[&str]) -> Value {
    let mut map = Map::new();
    for (key, value) in properties {
        map.insert(key.into(), value);
    }
    let mut schema = Map::new();
    schema.insert("type".into(), json!("object"));
    schema.insert("properties".into(), Value::Object(map));
    if !required.is_empty() {
        schema.insert("required".into(), json!(required));
    }
    Value::Object(schema)
}

/// The six compiled declarations (`defineTool` → name, description, parameters), in registration order.
pub fn definitions(config: &Config) -> Vec<ToolDefinition> {
    let background = config.enable_run_in_background;
    let session = |description: &str| ("sessionId", param("string", description));
    let mut send_properties = vec![
        session("Terminal session id returned by terminal_open or terminal_list."),
        ("text", param("string", "UTF-8 text to write to the terminal.")),
        (
            "submit",
            param(
                "boolean",
                "Submit Enter after text (default true). Set false for control characters or incomplete REPL input.",
            ),
        ),
    ];
    if background {
        send_properties.push((
            "run_in_background",
            param(
                "boolean",
                "Return a job id immediately; collect with job_output or stop with job_kill.",
            ),
        ));
    }
    let mut signal = param(
        "string",
        "Signal to deliver. Shell-targeted SIGKILL is rejected; use terminal_close.",
    );
    signal["enum"] = json!(SIGNALS);
    let define = |name: &str, description: String, parameters: Value| ToolDefinition {
        name: name.into(),
        description,
        parameters,
        defer_loading: false,
    };
    vec![
        define(
            "terminal_open",
            "Create a persistent, owner-isolated terminal session from a registered backend type. Use this for shell or REPL state that must survive across tool calls.".into(),
            object(
                vec![
                    ("type", param("string", "Registered terminal backend type, usually \"shell\".")),
                    ("name", param("string", "Optional owner-local display name such as \"main\" or \"gdb\".")),
                    ("cwd", param("string", "Initial working directory, relative to the Session current directory when not absolute.")),
                ],
                &["type"],
            ),
        ),
        define(
            "terminal_send",
            format!(
                "Send text to a persistent terminal. By default Enter is submitted and the call waits for a prompt, stdin wait, output silence, timeout, or session exit.{}",
                if background { " Background mode returns a job id for job_output/job_kill." } else { "" }
            ),
            object(send_properties, &["sessionId", "text"]),
        ),
        define(
            "terminal_read",
            "Read a bounded page of retained output from a persistent terminal without sending input.".into(),
            object(
                vec![
                    session("Terminal session id."),
                    ("offset", param("number", "Newest-relative line offset (default 0).")),
                    ("count", param("number", "Requested line count (default 500; backend caps apply).")),
                ],
                &["sessionId"],
            ),
        ),
        define(
            "terminal_signal",
            "Send an allowed signal to the current foreground process group of a persistent terminal.".into(),
            object(vec![session("Terminal session id."), ("signal", signal)], &["sessionId", "signal"]),
        ),
        define(
            "terminal_close",
            "Close one persistent terminal and wait until its captured owned process tree is gone.".into(),
            object(vec![session("Terminal session id.")], &["sessionId"]),
        ),
        define(
            "terminal_list",
            "List persistent terminal sessions owned by the current agent.".into(),
            object(vec![], &[]),
        ),
    ]
}

/// The services one call reaches.
#[derive(Clone)]
pub struct Services {
    pub terminals: Arc<dyn Terminals>,
    pub working_directory: Arc<dyn WorkingDirectory>,
    /// `ctx.get('jobs')`: absent when no job registry is installed.
    pub jobs: Option<Arc<dyn BackgroundJobs>>,
}

/// One call as the tools see it (`exec`).
pub struct Call {
    pub name: String,
    pub arguments: Value,
    /// `exec.agent`; the port's invocations always carry one.
    pub agent: Option<AgentRef>,
    pub call_id: String,
    /// `exec.rootCallId ?? callId`. The port's `ToolInvocation` carries no root id yet, so callers pass `call_id`.
    pub root_call_id: String,
    pub signal: Signal,
}

/// A thrown tool error: its message (`toolErrorResult` renders `Error: <message>`) and `{ name, code }` info.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolError {
    pub message: String,
    pub info: Option<(String, String)>,
    /// An `Error` named `AbortError` without `HarnessError` identity: after caller cancellation the pipeline
    /// reports it as `{ name: 'AbortError', code: 'ABORTED' }` (`isUnclassifiedCancellation`).
    pub unclassified_abort: bool,
}

impl ToolError {
    fn args(violations: Vec<String>) -> Self {
        Self {
            message: format!("invalid arguments: {}", violations.join("; ")),
            info: Some(("ToolArgsError".into(), "INVALID_ARGS".into())),
            ..Default::default()
        }
    }
    fn unavailable(message: &str) -> Self {
        Self {
            message: message.into(),
            info: Some(("ToolContextUnavailableError".into(), "TOOL_CONTEXT_UNAVAILABLE".into())),
            ..Default::default()
        }
    }
    fn aborted() -> Self {
        Self {
            message: "terminal send aborted".into(),
            info: Some(("AbortError".into(), "ABORTED".into())),
            ..Default::default()
        }
    }
}

impl From<Failure> for ToolError {
    fn from(failure: Failure) -> Self {
        Self {
            unclassified_abort: failure.name == "AbortError" && failure.code.is_none(),
            info: failure.code.map(|code| (failure.name, code)),
            message: failure.message,
        }
    }
}

fn require_agent(agent: &Option<AgentRef>) -> Result<AgentRef, ToolError> {
    agent
        .clone()
        .ok_or_else(|| ToolError::unavailable("terminal tools require an initiating agent"))
}

fn session_id(args: &Value) -> Result<String, ToolError> {
    let id = args["sessionId"].as_str().unwrap_or_default();
    if id.is_empty() {
        return Err(ToolError::args(vec![
            "sessionId must be a non-empty string".into(),
        ]));
    }
    Ok(id.to_owned())
}

fn send_detail(result: &SendResult) -> String {
    match &result.session_status {
        SessionStatus::Running => format!("wait: {}", result.wait_reason.as_str()),
        SessionStatus::Exited { exit_code, signal } => format!(
            "session exited: {}",
            match (exit_code, signal) {
                (Some(code), _) => code.to_string(),
                (None, Some(signal)) => signal.clone(),
                (None, None) => "unknown".into(),
            }
        ),
    }
}

/// Run one call and render its text, before `finalizeContent`.
pub async fn execute(
    services: &Services,
    config: &Config,
    call: Call,
) -> Result<(String, Value), ToolError> {
    let definition = definitions(config)
        .into_iter()
        .find(|definition| definition.name == call.name)
        .ok_or_else(|| ToolError {
            message: format!("Unknown tool: {}", call.name),
            info: None,
            ..Default::default()
        })?;
    // JSON `null` is a non-object argument value (the fs helper reads `null` as omitted arguments).
    if call.arguments.is_null() {
        return Err(ToolError {
            message: "invalid arguments: \"arguments\" must be an object".into(),
            info: Some(("ToolArgsError".into(), "INVALID_ARGS".into())),
            ..Default::default()
        });
    }
    let args =
        crate::plugins::fs::schema::checked_arguments(&definition.parameters, &call.arguments)
            .map_err(|failure| ToolError {
                message: failure.message,
                info: Some(("ToolArgsError".into(), "INVALID_ARGS".into())),
                ..Default::default()
            })?;
    let max = config.max_result_bytes;
    match call.name.as_str() {
        "terminal_open" => {
            let kind = args["type"].as_str().unwrap_or_default();
            if kind.is_empty() {
                return Err(ToolError::args(vec![
                    "type must be a non-empty string".into()
                ]));
            }
            let owner = require_agent(&call.agent)?;
            let cwd = services
                .working_directory
                .ensure(&owner, call.signal.clone())
                .await?;
            let cwd = match args.get("cwd").and_then(Value::as_str) {
                None => cwd,
                Some(relative) => crate::plugins::fs::paths::resolve(&[&cwd, relative]),
            };
            let request = SpawnRequest {
                r#type: kind.to_owned(),
                name: args.get("name").and_then(Value::as_str).map(str::to_owned),
                cwd,
            };
            let result = services
                .terminals
                .spawn(&owner, request, call.signal.clone())
                .await?;
            Ok((
                render::render_spawn(&result.snapshot, &result.motd, max),
                snapshot_value(&result.snapshot, Some(&result.motd)),
            ))
        }
        "terminal_send" => {
            let owner = require_agent(&call.agent)?;
            let id = session_id(&args)?;
            let text = args["text"].as_str().unwrap_or_default().to_owned();
            let submit = args.get("submit").and_then(Value::as_bool).unwrap_or(true);
            if args.get("run_in_background") == Some(&Value::Bool(true)) {
                if !config.enable_run_in_background {
                    return Err(ToolError::args(vec![
                        "run_in_background is disabled by tool-terminal configuration (enableRunInBackground: false)"
                            .into(),
                    ]));
                }
                let Some(jobs) = services.jobs.clone() else {
                    return Err(ToolError::unavailable(
                        "background terminal sends require @deepseek-ai/dsh-jobs and @deepseek-ai/dsh-tool-jobs",
                    ));
                };
                let source = SendSource::default();
                let terminals = services.terminals.clone();
                let bound = source.clone();
                let run_owner = owner.clone();
                let run_id = id.clone();
                let label = format!("{id}: {}", if text.is_empty() { "(input)" } else { &text });
                let run = Box::new(move || -> Result<JobHooks, Failure> {
                    let started = terminals.start_send(
                        &run_owner,
                        &run_id,
                        SendRequest {
                            text,
                            submit,
                            signal: None,
                        },
                    )?;
                    bound.bind(started.clone());
                    let cancel_requested = Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let requested = cancel_requested.clone();
                    let cancelled = started.clone();
                    let done = started.done();
                    Ok(JobHooks {
                        cancel: Arc::new(move || {
                            requested.store(true, std::sync::atomic::Ordering::SeqCst);
                            cancelled.cancel();
                        }),
                        done: Box::pin(async move {
                            match done.await {
                                Ok(result) => JobOutcome {
                                    status: if cancel_requested
                                        .load(std::sync::atomic::Ordering::SeqCst)
                                    {
                                        "killed"
                                    } else {
                                        "completed"
                                    },
                                    detail: send_detail(&result),
                                },
                                Err(failure) => JobOutcome {
                                    status: "failed",
                                    detail: failure.to_js_string(),
                                },
                            }
                        }),
                    })
                });
                let job_id = jobs
                    .start(JobSpec {
                        kind: "pty-send".into(),
                        label,
                        call_id: call.call_id.clone(),
                        root_call_id: call.root_call_id.clone(),
                        owner: owner.id(),
                        output_limit_bytes: max,
                        source,
                        run,
                    })
                    .map_err(|message| ToolError {
                        message,
                        ..Default::default()
                    })?;
                let text = format!("started background job {job_id}");
                return Ok((text, json!({ "kind": "background", "jobId": job_id })));
            }
            let operation = services.terminals.start_send(
                &owner,
                &id,
                SendRequest {
                    text,
                    submit,
                    signal: Some(call.signal.clone()),
                },
            )?;
            let result = operation.done().await?;
            if *call.signal.borrow() {
                return Err(ToolError::aborted());
            }
            Ok((render::render_send(&result, max), send_value(&result)))
        }
        "terminal_read" => {
            let owner = require_agent(&call.agent)?;
            let id = session_id(&args)?;
            let request = ReadRequest {
                offset: args.get("offset").and_then(Value::as_f64),
                count: args.get("count").and_then(Value::as_f64),
            };
            let result = services.terminals.read(&owner, &id, request)?;
            Ok((render::render_read(&result, max), read_value(&result)))
        }
        "terminal_signal" => {
            let owner = require_agent(&call.agent)?;
            let id = session_id(&args)?;
            let signal = args["signal"].as_str().unwrap_or_default().to_owned();
            let target = services.terminals.signal(&owner, &id, &signal).await?;
            Ok((
                format!("delivered {signal} to foreground process group {target}"),
                json!({ "delivered": true, "targetPgid": target }),
            ))
        }
        "terminal_close" => {
            let id = session_id(&args)?;
            let owner = require_agent(&call.agent)?;
            let closed = services.terminals.kill(&owner, &id).await?;
            let text = if closed {
                format!("closed terminal session {id}")
            } else {
                format!("terminal session {id} was already closing")
            };
            let outcome = if closed { "closed" } else { "already-closing" };
            Ok((text, json!({ "sessionId": id, "outcome": outcome })))
        }
        "terminal_list" => {
            let owner = require_agent(&call.agent)?;
            let sessions = services.terminals.list(&owner);
            let value = Value::Array(sessions.iter().map(|session| snapshot_value(session, None)).collect());
            Ok((render::render_list(&sessions, max), value))
        }
        other => Err(ToolError {
            message: format!("Unknown tool: {other}"),
            info: None,
            ..Default::default()
        }),
    }
}

/// `execute` plus `toolErrorResult` and `finalizeContent`: the settled single text block and its error flag.
pub async fn run(services: &Services, config: &Config, call: Call) -> (String, bool) {
    let (text, is_error) = match execute(services, config, call).await {
        Ok((text, _)) => (text, false),
        Err(error) => (format!("Error: {}", error.message), true),
    };
    (
        render::bound_terminal_text(&text, config.max_result_bytes),
        is_error,
    )
}

/// The registry handler of one tool name.
pub struct TerminalTool {
    pub services: Services,
    pub config: Config,
}

impl ToolHandler for TerminalTool {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let services = self.services.clone();
        let config = self.config;
        Box::pin(async move {
            let cancelled = call.signal.clone();
            let call = Call {
                // ToolInvocation carries no rootCallId; a top-level call is its own root.
                root_call_id: call.call_id.clone(),
                call_id: call.call_id,
                name: call.name,
                arguments: call.arguments,
                agent: Some(call.agent),
                signal: call.signal,
            };
            match execute(&services, &config, call).await {
                Ok((text, value)) => ToolOutcome::success(vec![json!({ "type": "text", "text": text })], value),
                Err(error) => ToolOutcome::failure(
                    error.message,
                    error
                        .info
                        .or_else(|| {
                            (error.unclassified_abort && *cancelled.borrow())
                                .then(|| ("AbortError".to_string(), "ABORTED".to_string()))
                        })
                        .map(|(name, code)| ToolErrorInfo {
                        name,
                        code,
                        ..ToolErrorInfo::default()
                    }),
                ),
            }
        })
    }

    /// `finalizeContent`: the raw text of the content, bounded to `maxResultBytes` (`textResult`).
    fn finalize_content(&self, _exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        let raw = raw_content_text(&outcome.content)?;
        Some(vec![json!({ "type": "text", "text": render::bound_terminal_text(&raw, self.config.max_result_bytes) })])
    }
}

#[cfg(test)]
pub(crate) fn raw_content_text_for_test(content: &[Value]) -> Option<String> {
    raw_content_text(content)
}

/// `rawContentText`: the concatenated text when every block is text.
fn raw_content_text(content: &[Value]) -> Option<String> {
    let mut text = String::new();
    for block in content {
        if block.get("type").and_then(Value::as_str) != Some("text") {
            return None;
        }
        text.push_str(block.get("text").and_then(Value::as_str)?);
    }
    Some(text)
}

fn status_value(status: &SessionStatus) -> Value {
    match status {
        SessionStatus::Running => json!({ "kind": "running" }),
        SessionStatus::Exited { exit_code, signal } => {
            json!({ "kind": "exited", "exitCode": exit_code, "signal": signal })
        }
    }
}

/// `TerminalSessionSnapshot` / `TerminalSpawnResult` as the tool returns it.
fn snapshot_value(snapshot: &SessionSnapshot, motd: Option<&str>) -> Value {
    let mut value = Map::new();
    value.insert("sessionId".into(), json!(snapshot.session_id));
    if let Some(name) = &snapshot.name {
        value.insert("name".into(), json!(name));
    }
    value.insert("type".into(), json!(snapshot.r#type));
    if let Some(pid) = snapshot.pid {
        value.insert("pid".into(), json!(pid));
    }
    value.insert("status".into(), status_value(&snapshot.status));
    if let Some(motd) = motd {
        value.insert("motd".into(), json!(motd));
    }
    Value::Object(value)
}

fn send_value(result: &SendResult) -> Value {
    json!({
        "kind": "foreground",
        "viewport": result.viewport,
        "waitReason": result.wait_reason.as_str(),
        "sessionStatus": status_value(&result.session_status),
        "truncated": result.truncated,
    })
}

fn read_value(result: &ReadResult) -> Value {
    json!({
        "text": result.text,
        "totalLines": result.total_lines,
        "lineBegin": result.line_begin,
        "lineEnd": result.line_end,
        "truncated": result.truncated,
    })
}

#[cfg(test)]
mod tests;
