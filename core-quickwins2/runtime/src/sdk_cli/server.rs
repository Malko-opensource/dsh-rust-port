//! `@deepseek-ai/dsh-sdk-jsonrpc-server` (packages/sdk/server/src): the SDK
//! JSON-RPC 2.0 peer over stdio.
//!
//! Design note (original 841f76d → Rust):
//! - index.ts `apply` → [`SdkServerPlugin`]: injects `agents` and
//!   `workingDirectory`, reads `maxTokensAsSuccess` / `startupWaitMs`,
//!   publishes the `sdkSessionActivation` readiness marker, and keeps the
//!   Rust-internal `sdkServer` handle the launcher serves stdio through.
//! - `JsonRpcLineTransport` (packages/sdk/protocol/src/transport.ts) →
//!   [`SdkServer::serve_lines`]: only a frame with a string or number `id`
//!   and a string `method` is a request; non-object `params` become `{}`;
//!   handler failures become `-32603` frames carrying the message. The
//!   server sends no requests of its own yet, so response frames and
//!   notifications are dropped.
//!   Each complete line is dispatched as it is drained: the request runs up
//!   to its first suspension before the next line (or end of input) is
//!   looked at, as `handleLine` does. An unterminated final fragment at end
//!   of input is dropped (`onInputEnd` drains complete lines only).
//! - Lifetime: end of input starts the shared shutdown at once (the app bin
//!   disposes the root on EOF); a successful `shutdown` request answers
//!   first and then ends serving. Racing `shutdown` requests share one
//!   teardown task, and every admitted `shutdown` reply is written before
//!   serving returns (and so before the launcher disposes the root). Other
//!   requests still answer when teardown released them; a request that is
//!   still blocked once no request task is runnable is abandoned at exit.
//!   Teardown removes the server's listeners before it disposes agents, so
//!   no notification follows the shutdown answer.
//! - Unload (`jsonrpc.serve` effect): an awaitable disposer runs the shared
//!   shutdown and then closes admission, so a retained handle stops serving.
//! - server.ts `HarnessSdkJsonRpcServer` → [`SdkServer`]: session records
//!   with their live failure and disposal time, shared session creations,
//!   ownership revalidation (`assertLiveAgent`) with the original's
//!   disposal-context texts, and `session/wait` over idle, status and a
//!   stable session sequence.
//! - query-content.ts, query-input.ts, query-activity.ts → [`query`].
//! - process-events.ts → [`RuntimeObservation`]: this launcher has no signal
//!   or failure hooks, so the only process event recorded is `stdin
//!   closed`; runtime teardown begins at EOF or after a `shutdown` answer.
mod query;
#[cfg(test)]
mod tests;
/// Node `path` in the host flavor. Interim: shared with the fs port by path
/// until `plugins::fs` is registered; then `use crate::plugins::fs::paths`.
#[allow(dead_code)]
#[path = "../plugins/fs/paths.rs"]
mod node_path;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentError, AgentOptions, AgentSetup, AgentStatus, ModelSelection,
    ResumeAgentOptions, SessionEvent,
};
use crate::plugin_host::registries::commands::Commands;
use crate::plugin_host::registries::llm::{Llm, LlmStream};
use crate::plugin_host::registries::working_directory::{working_directory, WorkingDirectoryService};
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind, Signal};
use crate::plugin_host::{Context, Effect, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::permissions::permission_presets::PermissionPresetService;
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, watch, OnceCell};

const INTERNAL_ERROR: i64 = -32603;
/// `MAX_TIMER_DELAY_MS` (@deepseek-ai/dsh-timeout).
const MAX_TIMER_DELAY_MS: u64 = 2_147_483_647;
const SHUTTING_DOWN: &str = "SDK server is shutting down";
const NOT_INITIALIZED: &str = "SDK server is not initialized";

/// Where protocol frames go: stdout in production, a capture in tests.
pub(crate) type Sink = Arc<dyn Fn(&str) + Send + Sync>;

/// One newline-delimited JSON-RPC writer.
#[derive(Clone)]
pub(crate) struct Transport {
    sink: Sink,
}

impl Transport {
    fn stdout() -> Self {
        let out = Arc::new(Mutex::new(std::io::stdout()));
        Self {
            sink: Arc::new(move |line: &str| {
                use std::io::Write;
                let mut out = out.lock().unwrap_or_else(|poison| poison.into_inner());
                // A closed stdout ends the protocol; the reader observes EOF.
                let _ = out.write_all(line.as_bytes()).and_then(|()| out.flush());
            }),
        }
    }

    #[cfg(test)]
    pub(crate) fn new(sink: Sink) -> Self {
        Self { sink }
    }

    fn write(&self, frame: Value) {
        let mut line = frame.to_string();
        line.push('\n');
        (self.sink)(&line);
    }

    pub(crate) fn notify(&self, method: &str, params: Value) {
        self.write(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    fn respond(&self, id: &Value, result: Result<Value, String>) {
        match result {
            Ok(result) => self.write(json!({"jsonrpc": "2.0", "id": id, "result": result})),
            Err(message) => self.write(json!({
                "jsonrpc": "2.0", "id": id, "error": {"code": INTERNAL_ERROR, "message": message},
            })),
        }
    }
}

/// `JsonRpcConfig` after schema defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Options {
    /// Report max-token subagent termination as success (`subagent.finished`).
    pub max_tokens_as_success: bool,
    /// Longest `initialize` wait for startup work; `0` skips it.
    pub startup_wait_ms: u64,
}

impl Options {
    /// `Config` (index.ts): `maxTokensAsSuccess` boolean default false,
    /// `startupWaitMs` natural ≤ `MAX_TIMER_DELAY_MS` default 0.
    pub(crate) fn parse(config: &Value) -> Result<Self, String> {
        let mut options = Self::default();
        if config.is_null() {
            return Ok(options);
        }
        let Some(map) = config.as_object() else {
            return Err(format!("expected object but got {config}"));
        };
        match map.get("maxTokensAsSuccess") {
            None | Some(Value::Null) => {}
            Some(Value::Bool(value)) => options.max_tokens_as_success = *value,
            Some(other) => return Err(format!("expected boolean but got {other}")),
        }
        match map.get("startupWaitMs") {
            None | Some(Value::Null) => {}
            Some(value) => {
                let number = value
                    .as_f64()
                    .ok_or_else(|| format!("expected number but got {value}"))?;
                if number < 0.0 || number.fract() != 0.0 {
                    return Err(format!("expected nonnegative integer but got {value}"));
                }
                if number > MAX_TIMER_DELAY_MS as f64 {
                    return Err(format!(
                        "expected number <= {MAX_TIMER_DELAY_MS} but got {value}"
                    ));
                }
                options.startup_wait_ms = number as u64;
            }
        }
        Ok(options)
    }
}

/// The route `initialize` configured.
#[derive(Clone)]
struct Route {
    cwd: String,
    provider: String,
    model: String,
    reasoning_effort: Option<String>,
    max_tokens: Option<u64>,
}

/// `SessionRecord`.
pub(crate) struct Record {
    agent: Arc<Agent>,
    /// The service that created `agent`: `rec.handle.dispose()` disposes
    /// through it without a lookup, which teardown may no longer see.
    agents: Arc<Agents>,
    /// Latest live failure not superseded by a later committed terminal:
    /// its message and the session sequence when it was observed.
    failure: Mutex<Option<(String, u64)>>,
    /// When the registry dropped this agent while the server still held it (ISO time).
    disposal: Mutex<Option<String>>,
}

type Creation = Arc<OnceCell<Result<Arc<Record>, String>>>;

/// What the server observes about the surrounding runtime (`RuntimeObservation`).
#[derive(Default)]
struct RuntimeObservation {
    /// Runtime teardown is in progress.
    unloading: bool,
    /// The last process event before teardown began: description and ISO time.
    last: Option<(String, String)>,
}

/// The server service: configuration and live state.
pub(crate) struct SdkServer {
    ctx: Context,
    transport: Transport,
    pub(crate) options: Options,
    route: Mutex<Option<Route>>,
    approval_requests: AtomicBool,
    user_questions: AtomicBool,
    sessions: Mutex<HashMap<String, Arc<Record>>>,
    creations: Mutex<HashMap<String, Creation>>,
    /// Commands still executing (`commandTasks`).
    commands: watch::Sender<usize>,
    activities: Arc<Mutex<Vec<Arc<query::QueryActivity>>>>,
    /// Server listeners, removed at teardown (`disposers`).
    listeners: Mutex<Vec<Effect>>,
    /// The server lifetime signal (`lifetime`): true once teardown begins.
    lifetime: watch::Sender<bool>,
    shutting_down: AtomicBool,
    shutdown_task: OnceCell<Result<Value, String>>,
    /// Set after a successful `shutdown` answer: serving ends.
    exit: watch::Sender<bool>,
    /// Set when the plugin unloads (`transport.close()`): admission ends.
    closed: watch::Sender<bool>,
    /// Admitted `shutdown` requests whose reply is not written yet.
    shutdown_replies: watch::Sender<usize>,
    /// Requests still in flight at end of input. They keep running through
    /// the root disposal the launcher starts next; unload settles them.
    parked: Mutex<Option<Requests>>,
    runtime: Mutex<RuntimeObservation>,
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// `@deepseek-ai/dsh-sdk-jsonrpc-server` (index.ts `apply`).
pub(crate) struct SdkServerPlugin;

impl Plugin for SdkServerPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-sdk-jsonrpc-server"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "workingDirectory"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        install(ctx, &config, Transport::stdout()).map(|_| ())
    }
}

/// Construct the server over `transport`, publish its services and
/// subscribe its listeners (index.ts `apply` and the server constructor).
pub(crate) fn install(
    ctx: &Context,
    config: &Value,
    transport: Transport,
) -> Result<Arc<SdkServer>, String> {
    let options = Options::parse(config)?;
    let server = Arc::new(SdkServer {
        ctx: ctx.clone(),
        transport,
        options,
        route: Mutex::default(),
        approval_requests: AtomicBool::new(false),
        user_questions: AtomicBool::new(false),
        sessions: Mutex::default(),
        creations: Mutex::default(),
        commands: watch::channel(0).0,
        activities: Arc::default(),
        listeners: Mutex::default(),
        lifetime: watch::channel(false).0,
        shutting_down: AtomicBool::new(false),
        shutdown_task: OnceCell::new(),
        exit: watch::channel(false).0,
        closed: watch::channel(false).0,
        shutdown_replies: watch::channel(0).0,
        parked: Mutex::default(),
        runtime: Mutex::default(),
    });
    server.subscribe()?;
    ctx.provide("sdkServer", server.clone(), Some(Arc::new(Opaque)))?;
    // Compositions can order Schedule after its activation handler is installed.
    ctx.provide("sdkSessionActivation", Arc::new(json!({"ready": true})), Some(Arc::new(Opaque)))?;
    // `jsonrpc.serve`: unloading awaits the shared shutdown, then closes the
    // transport. The fiber's disposal (and `Root::settle`) joins this task.
    let weak = Arc::downgrade(&server);
    ctx.effect_async(move || {
        // Root disposal tears the other fibers down alongside this one; the
        // original finishes this plugin's effect before disposing them, so
        // the server's own activities and listeners go before any agent
        // teardown can notify.
        if let Some(server) = weak.upgrade() {
            server.release_listeners();
        }
        let weak = weak.clone();
        Box::pin(async move {
            let Some(server) = weak.upgrade() else { return };
            let result = server.shutdown().await;
            server.closed.send_replace(true);
            if let Err(error) = result {
                server.ctx.warn(format!("SDK server teardown failed: {error}"));
            }
            // Requests in flight at end of input answer what root disposal
            // released them with before the root finishes disposing.
            let parked = server.parked.lock().unwrap().take();
            if let Some(requests) = parked {
                server.finish_requests(requests).await;
            }
        })
    })?;
    Ok(server)
}

fn same_agent(handle: &AgentRef, agent: &Arc<Agent>) -> bool {
    Arc::as_ptr(handle) as *const u8 == Arc::as_ptr(agent) as *const u8
}

/// `agent.session.seq`: the sequence the next event receives.
fn next_seq(agent: &Agent) -> u64 {
    agent.seq()
}

/// `new Date().toISOString()`.
fn iso_now() -> String {
    chrono::Utc::now()
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

/// `String(value)` for a JSON value.
fn js_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) => "null".into(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                other => js_string(Some(other)),
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(other) => other.to_string(),
    }
}

/// Node's `ERR_INVALID_ARG_TYPE` "Received …" suffix.
fn node_received(value: Option<&Value>) -> String {
    match value {
        None => "Received undefined".into(),
        Some(Value::Null) => "Received null".into(),
        Some(Value::Bool(value)) => format!("Received type boolean ({value})"),
        Some(Value::Number(value)) => format!("Received type number ({value})"),
        Some(Value::String(value)) => format!("Received type string ('{value}')"),
        Some(Value::Array(_)) => "Received an instance of Array".into(),
        Some(Value::Object(_)) => "Received an instance of Object".into(),
    }
}

/// `path.resolve(value)` in the host flavor (drive letters and UNC on Windows).
fn resolve_path(value: &str) -> String {
    node_path::resolve(&[value])
}

/// `fs.processPath(await fs.resolve(dir))` of the local backend: the real
/// path of the longest existing ancestor joined with the rest. Interim: used
/// only when an `fs` service is composed, until the fs port exposes these
/// two operations through the host.
/// The resume selection (server.ts createSession `setup`): the initialized
/// route, keeping the restored reasoning effort when the route names none
/// and the restored selection is the same provider and model.
fn resumed_selection(mut selection: ModelSelection, previous: Option<ModelSelection>) -> ModelSelection {
    if selection.reasoning_effort.is_none() {
        if let Some(previous) = previous.filter(|previous| {
            previous.provider == selection.provider && previous.model == selection.model
        }) {
            selection.reasoning_effort = previous.reasoning_effort;
        }
    }
    selection
}

fn real_directory(dir: &str) -> String {
    let mut rest = Vec::new();
    let mut current = Some(std::path::Path::new(dir));
    while let Some(candidate) = current {
        if let Ok(mut real) = dunce::canonicalize(candidate) {
            for part in rest.iter().rev() {
                real.push(part);
            }
            return real.to_string_lossy().into_owned();
        }
        if let Some(name) = candidate.file_name() {
            rest.push(name.to_owned());
        }
        current = candidate.parent();
    }
    dir.to_owned()
}

/// The process zone ICU samples on Windows: `TZ`, else the system zone
/// (`GetDynamicTimeZoneInformation` mapped through CLDR `windowsZones`).
/// Known difference: an unmappable system zone reads as UTC here, where ICU
/// reports `Etc/Unknown` and the prompt records no zone.
#[cfg(windows)]
fn process_time_zone() -> Option<String> {
    let tz = std::env::var("TZ").ok();
    crate::experimental::liveshare_protocol::js_date::windows_host_zone(tz.as_deref())
        .iana_name()
        .map(str::to_owned)
}

/// The process zone ICU samples: `TZ`, else the `/etc/localtime` link.
#[cfg(not(windows))]
fn process_time_zone() -> Option<String> {
    let raw = match std::env::var("TZ") {
        Ok(value) => value.strip_prefix(':').unwrap_or(&value).to_owned(),
        Err(_) => std::fs::read_link("/etc/localtime")
            .ok()?
            .to_string_lossy()
            .into_owned(),
    };
    Some(match raw.find("zoneinfo/") {
        Some(index) => raw[index + "zoneinfo/".len()..].to_owned(),
        None => raw,
    })
}

/// `promptTimeZone`: an explicit zone must canonicalize; an omitted one
/// samples the process zone, and an unusable sample records none.
fn prompt_time_zone(requested: Option<&str>) -> Result<Option<String>, String> {
    if let Some(requested) = requested {
        return crate::schedule_calendar::canonical_zone(requested)
            .map(|zone| Some(zone.to_owned()))
            .map_err(|_| {
                format!(
                    "timeZone must be UTC or a valid IANA Area/Location name: {}",
                    Value::String(requested.to_owned())
                )
            });
    }
    Ok(process_time_zone().and_then(|zone| {
        crate::schedule_calendar::canonical_zone(&zone)
            .ok()
            .map(str::to_owned)
    }))
}

/// `Number.isSafeInteger(value) && value > 0`.
fn positive_safe_integer(value: &Value) -> Option<u64> {
    let number = value.as_f64()?;
    (number.fract() == 0.0 && number > 0.0 && number <= 9_007_199_254_740_991.0)
        .then_some(number as u64)
}

impl SdkServer {
    /// The server's listeners (constructor of `HarnessSdkJsonRpcServer`).
    fn subscribe(self: &Arc<Self>) -> Result<(), String> {
        let mut listeners = Vec::new();
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<SessionEvent>(Arc::new(
            move |agent: &AgentRef, event: &Value| {
                let Some(server) = weak.upgrade() else { return };
                let id = agent.id();
                if event["type"] == "turn/end" {
                    let record = server.sessions.lock().unwrap().get(&id).cloned();
                    if let Some(record) = record.filter(|record| same_agent(agent, &record.agent)) {
                        let seq = event["seq"].as_u64().unwrap_or_default();
                        let mut failure = record.failure.lock().unwrap();
                        if failure.as_ref().is_some_and(|(_, at)| seq >= *at) {
                            *failure = None;
                        }
                    }
                }
                server
                    .transport
                    .notify("session.event", json!({"sessionId": id, "event": event}));
            },
        ))?);
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<AgentError>(Arc::new(
            move |agent: &AgentRef, _turn: u64, _step: u64, error: &str| {
                let Some(server) = weak.upgrade() else { return };
                let record = server.sessions.lock().unwrap().get(&agent.id()).cloned();
                if let Some(record) = record.filter(|record| same_agent(agent, &record.agent)) {
                    let at = next_seq(&record.agent);
                    *record.failure.lock().unwrap() = Some((error.to_owned(), at));
                }
            },
        ))?);
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            let Some(server) = weak.upgrade() else { return };
            let record = server.sessions.lock().unwrap().get(&agent.id()).cloned();
            if let Some(record) = record.filter(|record| same_agent(agent, &record.agent)) {
                *record.disposal.lock().unwrap() = Some(iso_now());
            }
        }))?);
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<AgentStatus>(Arc::new(
            move |agent: &AgentRef, status: &str| {
                let Some(server) = weak.upgrade() else { return };
                server.transport.notify(
                    "session.status",
                    json!({"sessionId": agent.id(), "status": status}),
                );
            },
        ))?);
        // `subagent.started`: a new in-process child Session (origin
        // `subagent` with a parent) was created.
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<crate::plugin_host::registries::agents::SessionCreated>(Arc::new(
            move |agent: &AgentRef| {
                let Some(server) = weak.upgrade() else { return };
                let header = agent.header();
                let Some(parent) = header.get("parentSession").and_then(Value::as_str) else { return };
                if header.get("origin").and_then(Value::as_str) != Some("subagent") {
                    return;
                }
                server.transport.notify(
                    "subagent.started",
                    json!({"parentSessionId": parent, "childSessionId": agent.id()}),
                );
            },
        ))?);
        // `subagent.finished`: an in-process child's run ended
        // (`subagent/end` with `local`); out-of-process runs are not reported.
        let weak = Arc::downgrade(self);
        listeners.push(self.ctx.on::<crate::plugins::subagent::lifecycle::SubagentEnd>(Arc::new(
            move |info: &Value| {
                let Some(server) = weak.upgrade() else { return };
                if info.get("local").and_then(Value::as_bool) != Some(true) {
                    return;
                }
                let stop = info.get("stopReason").and_then(Value::as_str).unwrap_or_default();
                let ok = stop == "completed" || (stop == "max-tokens" && server.options.max_tokens_as_success);
                let mut payload = json!({
                    "provider": info.get("provider").cloned().unwrap_or(Value::Null),
                    "agentId": info.get("id").cloned().unwrap_or(Value::Null),
                    "parentSessionId": info.get("parentSessionId").cloned().unwrap_or(Value::Null),
                    "childSessionId": info.get("id").cloned().unwrap_or(Value::Null),
                    "status": if ok { "ok" } else { "error" },
                    "stopReason": stop,
                });
                if let Some(message) = info.get("lastAssistantMessage") {
                    payload["lastAssistantMessage"] = message.clone();
                }
                server.transport.notify("subagent.finished", payload);
            },
        ))?);
        *self.listeners.lock().unwrap() = listeners;
        Ok(())
    }

    fn signal(&self) -> Signal {
        self.lifetime.subscribe()
    }

    fn throw_if_aborted(&self) -> Result<(), String> {
        if *self.lifetime.borrow() {
            return Err(SHUTTING_DOWN.into());
        }
        Ok(())
    }

    fn shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::SeqCst)
    }

    fn route(&self) -> Result<Route, String> {
        self.route
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| NOT_INITIALIZED.to_owned())
    }

    fn initialized(&self) -> bool {
        self.route.lock().unwrap().is_some()
    }

    fn agents(&self) -> Result<Arc<Agents>, String> {
        self.ctx
            .get::<Agents>("agents")
            .ok_or_else(|| "the agents service is unavailable".to_owned())
    }

    /// `initialize`: validate and configure the SDK route.
    async fn initialize(&self, params: &Map<String, Value>) -> Result<Value, String> {
        if params
            .get("approvalRequests")
            .is_some_and(|value| !value.is_boolean())
        {
            return Err("initialize approvalRequests must be a boolean".into());
        }
        let reasoning_effort = match params.get("reasoningEffort") {
            None => None,
            Some(Value::String(effort)) if !effort.is_empty() => Some(effort.clone()),
            Some(_) => return Err("initialize reasoningEffort must be a non-empty string".into()),
        };
        let max_tokens = match params.get("maxTokens") {
            None => None,
            Some(value) => Some(
                positive_safe_integer(value)
                    .ok_or("initialize maxTokens must be a positive safe integer")?,
            ),
        };
        let cwd = match params.get("cwd") {
            Some(Value::String(cwd)) => resolve_path(cwd),
            other => {
                return Err(format!(
                    "The \"paths[0]\" argument must be of type string. {}",
                    node_received(other)
                ))
            }
        };
        // `entry.id === provider` and `provider !== 'deepseek-official'` are
        // strict: only a string names a provider; others are stringified for
        // the message only.
        let provider_id = params.get("provider").and_then(Value::as_str);
        let provider = js_string(params.get("provider"));
        let model = js_string(params.get("model"));
        let llm = self.ctx.get::<Llm>("llm");
        let registered = provider_id
            .is_some_and(|id| llm.as_ref().is_some_and(|llm| llm.has_provider(id)));
        if !registered {
            if provider_id != Some("deepseek-official") {
                return Err(format!("no adapter registered for provider \"{provider}\""));
            }
            // The original mounts the DeepSeek API-key route here. This build
            // has none: only an `llm/stream` interceptor (llm-replay) that
            // serves every call stands in for it.
            if !self.ctx.handles::<LlmStream>() {
                return Err("no adapter registered for provider \"deepseek-official\", and the DeepSeek fallback route is not available in the Rust runtime".into());
            }
        }
        if llm.is_none() {
            return Err("the llm service is unavailable".into());
        }
        // `llm.resolveCallConfig(...)` has no host equivalent yet (spine ask 19).
        self.await_startup().await;
        *self.route.lock().unwrap() = Some(Route {
            cwd,
            provider,
            model,
            reasoning_effort,
            max_tokens,
        });
        self.approval_requests.store(
            params.get("approvalRequests") == Some(&Value::Bool(true)),
            Ordering::SeqCst,
        );
        self.user_questions.store(
            params
                .get("capabilities")
                .and_then(|capabilities| capabilities.get("userQuestions"))
                == Some(&Value::Bool(true)),
            Ordering::SeqCst,
        );
        Ok(json!({"serverInfo": {"name": "deepseek-harness-sdk-runtime", "version": "0.0.1"}}))
    }

    /// `awaitStartup`: wait, for at most `startupWaitMs`, until no MCP
    /// manager server is in its first connection attempt, so its tools reach
    /// the first prompt. An exhausted budget logs the servers still pending.
    async fn await_startup(&self) {
        use crate::plugins::mcp::manager::McpServerManager;
        let timeout_ms = self.options.startup_wait_ms;
        let Some(manager) = self.ctx.get::<McpServerManager>("mcpManager") else {
            return;
        };
        if timeout_ms == 0 {
            return;
        }
        let signal = crate::plugins::mcp::wire::signal::AbortSignal::timeout(timeout_ms);
        let pending = manager.when_settled(signal).await;
        if !pending.is_empty() {
            self.ctx.warn(format!(
                "sdk-jsonrpc-server: initialize continues after {timeout_ms} ms while MCP servers are still connecting: {}",
                pending.join(", ")
            ));
        }
    }

    /// `prompt`: queue one identified prompt.
    async fn prompt(
        &self,
        session_id: Option<&Value>,
        blocks: Option<Value>,
        time_zone: Option<&str>,
    ) -> Result<Value, String> {
        if !self.initialized() {
            return Err(NOT_INITIALIZED.into());
        }
        let zone = prompt_time_zone(time_zone)?;
        // Upstream brands whatever value arrives; Rust session ids are
        // strings, so a non-string id is refused here (known difference).
        let session_id = session_id
            .and_then(Value::as_str)
            .ok_or("sessionId must be a string")?;
        let record = self.get_or_create(session_id).await?;
        self.throw_if_aborted()?;
        // An agent-loop reload disposes the loop's agents while this record
        // survives: validate it against the live registry before delivery.
        self.assert_live(&record, session_id)?;
        let content = self.durable_prompt_content(blocks).await?;
        self.throw_if_aborted()?;
        self.assert_live(&record, session_id)?;
        let mut source = json!({"kind": "user"});
        if let Some(zone) = zone {
            source["clientTimeZone"] = zone.into();
        }
        let id = crate::plugins::new_id();
        let message = json!({"content": content, "source": source, "role": "user", "id": id});
        record.agent.followup(message)?;
        Ok(json!({"messageId": id}))
    }

    /// `durablePromptContent`: encoded images enter the attachment store.
    /// Malformed `contentBlocks` fail where `blocks.filter(encodedImage)`
    /// throws, with V8's messages.
    async fn durable_prompt_content(&self, blocks: Option<Value>) -> Result<Value, String> {
        let items = match blocks {
            None => return Err("Cannot read properties of undefined (reading 'filter')".into()),
            Some(Value::Null) => return Err("Cannot read properties of null (reading 'filter')".into()),
            Some(Value::Array(items)) => items,
            Some(_) => return Err("blocks.filter is not a function".into()),
        };
        // `'data' in block` throws for a primitive whose type is "image",
        // which JSON cannot produce: only objects carry `type`.
        let encoded = |block: &Value| block["type"] == "image" && block.get("data").is_some();
        let mut images = Vec::new();
        for block in &items {
            if block.is_null() {
                return Err("Cannot read properties of null (reading 'type')".into());
            }
            if encoded(block) {
                images.push(encoded_image(block)?);
            }
        }
        if images.is_empty() {
            return Ok(Value::Array(items));
        }
        let store = crate::plugins::attachments::attachments(&self.ctx)
            .ok_or("SDK image prompt requires an attachment store")?;
        let refs = crate::plugins::attachments::admit_encoded_images(store.as_ref(), images)
            .await
            .map_err(|failure| crate::plugins::attachments::failure_message(&failure))?;
        let mut refs = refs.into_iter();
        items
            .into_iter()
            .map(|block| {
                if !encoded(&block) {
                    return Ok(block);
                }
                let reference = refs.next().ok_or("SDK image prompt: incomplete attachment batch")?;
                let attachment = serde_json::to_value(&reference).map_err(|error| error.to_string())?;
                Ok(json!({"type": "image", "attachment": attachment}))
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    }

    /// `session/query`: a recognized native command, else a prompt.
    async fn query(
        &self,
        session_id: &str,
        blocks: Vec<Value>,
        time_zone: Option<&str>,
    ) -> Result<Value, String> {
        if !self.initialized() {
            return Err(NOT_INITIALIZED.into());
        }
        if self.shutting_down() {
            return Err(SHUTTING_DOWN.into());
        }
        if let Some(zone) = time_zone {
            prompt_time_zone(Some(zone))?;
        }
        let text_index = blocks.iter().position(|block| block["type"] == "text");
        let text = text_index.and_then(|index| blocks[index]["text"].as_str());
        if let Some(text) = text.filter(|text| query::js_trim(text).starts_with('/')) {
            if let Some(commands) = self.ctx.get::<Commands>("commands") {
                let record = self.get_or_create(session_id).await?;
                self.throw_if_aborted()?;
                self.assert_live(&record, session_id)?;
                // `commands.list(rec.handle.agent)`: global definitions with
                // the receiving agent's scoped shadows.
                let receiver: AgentRef = record.agent.clone();
                if let Some(line) = query::query_command(text, &commands.list_for(&receiver)) {
                    let images = query::query_command_images(&blocks, text_index.unwrap_or(0))?;
                    return self.run_command(&record, &commands, &line, images).await;
                }
            }
        }
        let session = Value::String(session_id.to_owned());
        let receipt = self
            .prompt(Some(&session), Some(Value::Array(blocks)), time_zone)
            .await?;
        Ok(json!({"kind": "prompt", "messageId": receipt["messageId"]}))
    }

    async fn run_command(
        &self,
        record: &Arc<Record>,
        commands: &Arc<Commands>,
        line: &str,
        images: Vec<Value>,
    ) -> Result<Value, String> {
        let activity = query::QueryActivity::observe(self, &record.agent)?;
        self.activities.lock().unwrap().push(activity.clone());
        let attachments = images
            .into_iter()
            .map(|image| {
                let mut attachment =
                    json!({"type": "image", "data": image["data"], "mediaType": image["mimeType"]});
                if let Some(name) = image.get("name") {
                    attachment["name"] = name.clone();
                }
                attachment
            })
            .collect();
        let handle: AgentRef = record.agent.clone();
        self.commands.send_modify(|count| *count += 1);
        let running = CommandGuard(&self.commands);
        let result = activity
            .invocation()
            .scope(commands.execute(&handle, line, attachments, self.signal()))
            .await;
        drop(running);
        let outcome = result.and_then(|execution| {
            execution
                .ok_or_else(|| "The selected command is unavailable in this SDK profile".to_owned())
        });
        match outcome {
            Ok(execution) => {
                activity.accept(&execution);
                Ok(json!({"kind": "command", "execution": execution.to_json()}))
            }
            Err(error) => {
                activity.close();
                Err(error)
            }
        }
    }

    /// `resume`: restore a persisted session without sending input.
    async fn resume(&self, session_id: &str, permission_mode: Option<&str>) -> Result<Value, String> {
        if !self.initialized() {
            return Err(NOT_INITIALIZED.into());
        }
        if self.shutting_down() {
            return Err(SHUTTING_DOWN.into());
        }
        let open = self.sessions.lock().unwrap().contains_key(session_id)
            || self.creations.lock().unwrap().contains_key(session_id);
        if open {
            return Err(format!(
                "SDK session is already open or opening: {session_id}"
            ));
        }
        self.open(session_id, true, permission_mode).await?;
        Ok(json!({}))
    }

    /// `wait`: an owned agent finished and stayed idle across the check.
    async fn wait(&self, session_id: &str) -> Result<Value, String> {
        if !self.initialized() {
            return Err(NOT_INITIALIZED.into());
        }
        let record = self
            .sessions
            .lock()
            .unwrap()
            .get(session_id)
            .cloned()
            .ok_or_else(|| format!("unknown SDK session: {session_id}"))?;
        let agent = record.agent.clone();
        loop {
            self.assert_live(&record, session_id)?;
            agent.when_idle().await;
            let idle_seq = next_seq(&agent);
            // `subagents.waitForTreeWork(agent)`: no subagent service is
            // composed in this build, so there is no descendant work; the
            // await still lets an idle listener wake the agent first.
            microtask().await;
            let children = false;
            self.assert_live(&record, session_id)?;
            if !children
                && agent.status() == AgentStatusKind::Idle
                && next_seq(&agent) == idle_seq
            {
                if let Some((error, _)) = record.failure.lock().unwrap().clone() {
                    return Err(error);
                }
                return Ok(json!({}));
            }
        }
    }

    /// `assertLiveAgent`: the record's agent is still the registry's.
    fn assert_live(&self, record: &Record, session_id: &str) -> Result<(), String> {
        let live = self
            .ctx
            .get::<Agents>("agents")
            .and_then(|agents| agents.get(&record.agent.id()))
            .is_some_and(|agent| Arc::ptr_eq(&agent, &record.agent));
        if live {
            return Ok(());
        }
        Err(format!(
            "session agent was disposed outside the server: {session_id}; {}",
            self.disposal_context(record)
        ))
    }

    fn disposal_context(&self, record: &Record) -> String {
        {
            let runtime = self.runtime.lock().unwrap();
            if runtime.unloading {
                return match &runtime.last {
                    None => "the runtime is shutting down; no process event was observed before teardown".into(),
                    Some((description, at)) => format!(
                        "the runtime is shutting down; last process event before teardown: {description} at {at}"
                    ),
                };
            }
        }
        if self.shutting_down() {
            return "the SDK server is shutting down".into();
        }
        let at = record
            .disposal
            .lock()
            .unwrap()
            .as_ref()
            .map(|at| format!(" at {at}"))
            .unwrap_or_default();
        format!("the agent loop was unloaded{at} while the runtime keeps running")
    }

    async fn working_directory_agent(&self, session_id: &str) -> Result<Arc<Agent>, String> {
        if !self.initialized() {
            return Err(NOT_INITIALIZED.into());
        }
        let record = self.get_or_create(session_id).await?;
        self.assert_live(&record, session_id)?;
        Ok(record.agent.clone())
    }

    fn working_directory_service(&self) -> Result<WorkingDirectoryService, String> {
        working_directory(&self.ctx).ok_or_else(|| "the workingDirectory service is unavailable".to_owned())
    }

    /// `getWorkingDirectory`: `workingDirectory.ensure(agent)`.
    async fn get_working_directory(&self, session_id: &str) -> Result<Value, String> {
        let agent: AgentRef = self.working_directory_agent(session_id).await?;
        let service = self.working_directory_service()?;
        Ok(json!({"cwd": service.ensure(&agent, None).await?}))
    }

    /// `setWorkingDirectory`: `workingDirectory.set(agent, path)`; the
    /// composed provider decides whether a change is possible.
    async fn set_working_directory(&self, session_id: &str, path: &str) -> Result<Value, String> {
        let agent: AgentRef = self.working_directory_agent(session_id).await?;
        let service = self.working_directory_service()?;
        Ok(json!({"cwd": service.set(&agent, path, None).await?}))
    }

    async fn get_or_create(&self, session_id: &str) -> Result<Arc<Record>, String> {
        if self.shutting_down() {
            return Err(SHUTTING_DOWN.into());
        }
        let existing = self.sessions.lock().unwrap().get(session_id).cloned();
        if let Some(record) = existing {
            return Ok(record);
        }
        self.open(session_id, false, None).await
    }

    /// `openSession`: one shared creation per session id.
    async fn open(
        &self,
        session_id: &str,
        resume: bool,
        permission_mode: Option<&str>,
    ) -> Result<Arc<Record>, String> {
        // The session map is read under the creations lock, so a lookup and
        // its reservation are one step even with concurrent request tasks.
        let creation: Creation = {
            let mut creations = self.creations.lock().unwrap();
            let existing = self.sessions.lock().unwrap().get(session_id).cloned();
            if resume {
                if existing.is_some() || creations.contains_key(session_id) {
                    return Err(format!("SDK session is already open or opening: {session_id}"));
                }
            } else if let Some(record) = existing {
                return Ok(record);
            }
            creations.entry(session_id.to_owned()).or_default().clone()
        };
        let result = creation
            .get_or_init(|| self.create(session_id, resume, permission_mode))
            .await
            .clone();
        let mut creations = self.creations.lock().unwrap();
        if creations
            .get(session_id)
            .is_some_and(|current| Arc::ptr_eq(current, &creation))
        {
            creations.remove(session_id);
        }
        result
    }

    /// `createSession`.
    async fn create(
        &self,
        session_id: &str,
        resume: bool,
        permission_mode: Option<&str>,
    ) -> Result<Arc<Record>, String> {
        let route = self.route()?;
        let permissions = match permission_mode {
            None => None,
            Some(mode) => {
                let permissions = self
                    .ctx
                    .get::<PermissionPresetService>("permissionPresets")
                    .ok_or("session/resume permissionMode requires the permission-presets service")?;
                permissions.resolve(mode)?;
                Some((permissions, mode.to_owned()))
            }
        };
        let agents = self.agents()?;
        let agent = if resume {
            let origin = self
                .ctx
                .get::<SessionPersistence>("sessionPersistence")
                .and_then(|persistence| {
                    persistence
                        .store
                        .header_for_id(&session_id.into())
                        .ok()
                        .flatten()
                })
                .and_then(|header| header.origin);
            if origin.as_deref() == Some("subagent") {
                return Err(format!("subagent session \"{session_id}\" cannot be resumed directly; resume its root session instead"));
            }
            // An explicit preset is persisted during setup, before the agent
            // runs; then the initialized route replaces the restored
            // Session's model selection (server.ts createSession).
            let agent_options = AgentOptions {
                provider: Some(route.provider.clone()),
                model: Some(route.model.clone()),
                reasoning_effort: route.reasoning_effort.clone(),
                max_tokens: route.max_tokens,
                ..AgentOptions::default()
            };
            let selected = ModelSelection {
                provider: route.provider.clone(),
                model: route.model.clone(),
                reasoning_effort: route.reasoning_effort.clone(),
            };
            let setup: AgentSetup = Box::new(move |_ctx: Context, agent: AgentRef| {
                Box::pin(async move {
                    if let Some((permissions, mode)) = permissions {
                        permissions.set(&agent, &mode)?;
                    }
                    agent.model_select(&resumed_selection(selected, agent.model_current()))
                })
            });
            agents
                .resume_owned(
                    None,
                    ResumeAgentOptions {
                        session_id: session_id.to_owned(),
                        agent_options,
                        signal: None,
                        setup: Some(setup),
                    },
                )
                .await?
        } else {
            // `fs.processPath(await fs.resolve(cwd))` with an fs service; the
            // lexically resolved directory without one.
            let cwd = if self.ctx.get_any("fs").is_some() {
                real_directory(&route.cwd)
            } else {
                route.cwd.clone()
            };
            agents
                .create(session_id, &cwd, &route.provider, &route.model)
                .await?
        };
        // `agentOptions.reasoningEffort` / `maxTokens` of a new Session: the
        // agents service's `create` takes only provider and model (spine ask 19).
        let _ = (&route.reasoning_effort, route.max_tokens);
        let record = Arc::new(Record {
            agent,
            agents: agents.clone(),
            failure: Mutex::default(),
            disposal: Mutex::default(),
        });
        self.sessions
            .lock()
            .unwrap()
            .insert(session_id.to_owned(), record.clone());
        Ok(record)
    }

    /// `shutdown`: one shared teardown for every caller.
    pub(crate) async fn shutdown(&self) -> Result<Value, String> {
        self.shutdown_task
            .get_or_init(|| self.perform_shutdown())
            .await
            .clone()
    }

    /// Close the query activities and dispose the server's own listeners
    /// (newest first); `perform_shutdown` finds nothing left to release.
    fn release_listeners(&self) {
        self.shutting_down.store(true, Ordering::SeqCst);
        let activities: Vec<_> = self.activities.lock().unwrap().clone();
        for activity in activities {
            activity.close();
        }
        let listeners = std::mem::take(&mut *self.listeners.lock().unwrap());
        for listener in listeners.into_iter().rev() {
            listener.dispose();
        }
    }

    async fn perform_shutdown(&self) -> Result<Value, String> {
        self.shutting_down.store(true, Ordering::SeqCst);
        self.lifetime.send_replace(true);
        let activities: Vec<_> = self.activities.lock().unwrap().clone();
        for activity in activities {
            activity.close();
        }
        let pending: Vec<Creation> = self.creations.lock().unwrap().values().cloned().collect();
        for creation in pending {
            let _ = creation
                .get_or_init(|| async { Err(SHUTTING_DOWN.to_owned()) })
                .await;
        }
        let mut commands = self.commands.subscribe();
        let _ = commands.wait_for(|count| *count == 0).await;
        self.creations.lock().unwrap().clear();
        let records: Vec<Arc<Record>> = self
            .sessions
            .lock()
            .unwrap()
            .drain()
            .map(|(_, record)| record)
            .collect();
        let listeners = std::mem::take(&mut *self.listeners.lock().unwrap());
        for listener in listeners.into_iter().rev() {
            listener.dispose();
        }
        let mut failures = Vec::new();
        // `rec.handle.dispose()` for each root handle, settled together;
        // only the server's own agents are disposed.
        let mut disposals = tokio::task::JoinSet::new();
        for record in records {
            disposals.spawn(async move { record.agents.dispose_agent(&record.agent).await });
        }
        while let Some(result) = disposals.join_next().await {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => failures.push(error),
                Err(error) => failures.push(error.to_string()),
            }
        }
        match failures.len() {
            0 => Ok(json!({})),
            1 => Err(failures.remove(0)),
            _ => Err("SDK server teardown failed".into()),
        }
    }

    /// `handleRequest`: dispatch one request to its typed handler.
    pub(crate) async fn handle(
        &self,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Value, String> {
        match method {
            "initialize" => self.initialize(params).await,
            "session/prompt" => {
                let zone = params.get("timeZone");
                if zone.is_some_and(|zone| !zone.is_string()) {
                    return Err("session/prompt timeZone must be a string".into());
                }
                let blocks = params.get("contentBlocks").cloned();
                self.prompt(params.get("sessionId"), blocks, zone.and_then(Value::as_str))
                    .await
            }
            "session/query" => {
                let session_id = params
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty());
                let keys_ok = params
                    .keys()
                    .all(|key| matches!(key.as_str(), "sessionId" | "contentBlocks" | "timeZone"));
                let Some(session_id) = session_id.filter(|_| keys_ok) else {
                    return Err("session/query requires a non-empty sessionId and contentBlocks, with an optional timeZone".into());
                };
                let zone = params.get("timeZone");
                if zone.is_some_and(|zone| !zone.is_string()) {
                    return Err("session/query timeZone must be a string".into());
                }
                let blocks = query::query_content(params.get("contentBlocks"))?;
                self.query(session_id, blocks, zone.and_then(Value::as_str))
                    .await
            }
            "session/resume" => {
                let Some(session_id) = params
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                else {
                    return Err("session/resume requires a non-empty sessionId string".into());
                };
                if let Some(key) = params
                    .keys()
                    .find(|key| key.as_str() != "sessionId" && key.as_str() != "permissionMode")
                {
                    return Err(format!(
                        "unknown session/resume parameter {}; expected sessionId and optional permissionMode",
                        Value::String(key.clone())
                    ));
                }
                let mode = match params.get("permissionMode") {
                    None => None,
                    Some(Value::String(mode)) if !mode.is_empty() => Some(mode.as_str()),
                    Some(_) => {
                        return Err("session/resume permissionMode must be a non-empty string".into())
                    }
                };
                self.resume(session_id, mode).await
            }
            "session/wait" => {
                let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
                    return Err("session/wait requires a sessionId string".into());
                };
                self.wait(session_id).await
            }
            "session/working-directory/get" | "session/working-directory/set" => {
                let Some(session_id) = params
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                else {
                    return Err("working-directory requests require a non-empty sessionId".into());
                };
                if method == "session/working-directory/get" {
                    return self.get_working_directory(session_id).await;
                }
                let Some(path) = params.get("path").and_then(Value::as_str) else {
                    return Err("working-directory set requires a path string".into());
                };
                self.set_working_directory(session_id, path).await
            }
            "shutdown" => self.shutdown().await,
            other => Err(format!(
                "unknown DeepSeek Harness SDK runtime method: {other}"
            )),
        }
    }

    /// Record a process event unless teardown already began (`observeRuntime`).
    fn observe(&self, description: &str) {
        let mut runtime = self.runtime.lock().unwrap();
        if !runtime.unloading {
            runtime.last = Some((description.to_owned(), iso_now()));
        }
    }

    fn begin_unloading(&self) {
        self.runtime.lock().unwrap().unloading = true;
    }

    /// Serve stdin until a successful `shutdown`, the end of input, or unload.
    pub async fn serve(self: Arc<Self>) -> Result<(), String> {
        self.serve_reader(std::io::stdin()).await
    }

    /// Serve the lines `reader` yields.
    pub(crate) async fn serve_reader(
        self: Arc<Self>,
        reader: impl std::io::Read + Send + 'static,
    ) -> Result<(), String> {
        self.serve_lines(pump_input(reader)).await
    }

    /// The line transport over `input` chunks; ends when input ends, a
    /// `shutdown` request succeeded, or the plugin unloaded.
    pub(crate) async fn serve_lines(
        self: Arc<Self>,
        mut input: mpsc::UnboundedReceiver<String>,
    ) -> Result<(), String> {
        let mut requests = Requests::default();
        let mut exit = self.exit.subscribe();
        let mut closed = self.closed.subscribe();
        let mut buffer = String::new();
        let ended = loop {
            let chunk = tokio::select! {
                biased;
                _ = exit.wait_for(|exit| *exit) => break false,
                _ = closed.wait_for(|closed| *closed) => break false,
                chunk = input.recv() => chunk,
            };
            // End of input drops an unterminated fragment (`onInputEnd`).
            let Some(chunk) = chunk else { break true };
            requests.reap();
            buffer.push_str(&chunk);
            // `drainLines`: dispatch every complete line in order.
            while let Some(newline) = buffer.find('\n') {
                let line: String = buffer.drain(..=newline).collect();
                let Some((id, method, params)) = request_frame(&line) else {
                    continue;
                };
                let shutdown = method == "shutdown";
                if shutdown {
                    self.shutdown_replies.send_modify(|count| *count += 1);
                }
                let server = self.clone();
                requests
                    .admit(async move {
                        if method == "initialize" {
                            // index.ts `await ctx.get('loader')?.await()`: no
                            // loader is composed, so this is the one
                            // suspension of `await undefined`; lines drained
                            // after it dispatch before initialize completes.
                            microtask().await;
                        }
                        let result = server.handle(&method, &params).await;
                        let succeeded = result.is_ok();
                        server.transport.respond(&id, result);
                        if shutdown {
                            server.shutdown_replies.send_modify(|count| *count -= 1);
                            if succeeded {
                                server.exit.send_replace(true);
                            }
                        }
                    })
                    .await;
            }
            // Node drains microtasks before the next `data` event: requests
            // suspended only on already-settled work finish first.
            requests.quiesce().await;
        };
        if ended {
            // End of input: the app bin disposes the root (sdk_cli.rs, after
            // `serve` returns). This server's shutdown runs from its unload
            // effect during that disposal, as `jsonrpc.serve`'s effect does,
            // and the requests in flight stay admitted until then, so a
            // pending wait observes the root leaving.
            self.observe("stdin closed");
            self.begin_unloading();
            *self.parked.lock().unwrap() = Some(requests);
            return Ok(());
        }
        if *self.exit.borrow() {
            self.begin_unloading();
        }
        self.finish_requests(requests).await;
        Ok(())
    }

    /// Every admitted `shutdown` reply is written before serving returns
    /// and the launcher disposes the root (plugin-apply.spec "answers
    /// shutdown before exiting 0 exactly once"); other requests teardown
    /// released still answer, and the rest are abandoned.
    async fn finish_requests(&self, requests: Requests) {
        let mut replies = self.shutdown_replies.subscribe();
        let _ = replies.wait_for(|count| *count == 0).await;
        requests.settle().await;
    }
}

/// One suspension on already-settled work (`await undefined`): the request
/// stays runnable, so [`Requests::quiesce`] lets it continue before teardown
/// abandons the blocked ones. `tokio::task::yield_now` defers its wake-up to
/// the scheduler's next park, so a request suspended there read as blocked
/// until then and a `settle` in the same scheduler tick aborted it (seen on
/// Windows: a pending `session/wait` got no reply at shutdown or EOF).
pub(crate) fn microtask() -> impl Future<Output = ()> {
    let mut yielded = false;
    std::future::poll_fn(move |cx| {
        if yielded {
            return std::task::Poll::Ready(());
        }
        yielded = true;
        cx.waker().wake_by_ref();
        std::task::Poll::Pending
    })
}

/// In-flight request tasks and whether each is runnable.
#[derive(Default)]
struct Requests {
    tasks: tokio::task::JoinSet<()>,
    flags: Vec<Arc<TaskFlags>>,
}

#[derive(Default)]
struct TaskFlags {
    /// Woken since its last poll (or never polled by its task yet).
    woken: AtomicBool,
    done: AtomicBool,
}

impl Requests {
    /// Run `request` up to its first suspension now (the synchronous prefix
    /// of `handleLine`), then continue it as a task.
    async fn admit(&mut self, request: impl Future<Output = ()> + Send + 'static) {
        let flags = Arc::new(TaskFlags::default());
        let mut task = Tracked {
            future: Box::pin(request),
            flags: flags.clone(),
        };
        let finished = std::future::poll_fn(|cx| {
            std::task::Poll::Ready(std::pin::Pin::new(&mut task).poll(cx).is_ready())
        })
        .await;
        if finished {
            return;
        }
        flags.woken.store(true, Ordering::SeqCst);
        self.flags.push(flags);
        self.tasks.spawn(task);
    }

    fn reap(&mut self) {
        while self.tasks.try_join_next().is_some() {}
        self.flags.retain(|flags| !flags.done.load(Ordering::SeqCst));
    }

    /// Let every runnable request run until none is (the microtask
    /// checkpoint after a `data` event or before exit).
    async fn quiesce(&mut self) {
        loop {
            self.reap();
            if !self.flags.iter().any(|flags| flags.woken.load(Ordering::SeqCst)) {
                break;
            }
            tokio::task::yield_now().await;
        }
    }

    /// Let every runnable request run until none is, then abandon the
    /// requests still blocked.
    async fn settle(mut self) {
        self.quiesce().await;
        self.tasks.abort_all();
        while self.tasks.join_next().await.is_some() {}
    }
}

/// A request future that records wake-ups and completion.
struct Tracked {
    future: std::pin::Pin<Box<dyn Future<Output = ()> + Send>>,
    flags: Arc<TaskFlags>,
}

struct FlagWaker {
    inner: std::task::Waker,
    flags: Arc<TaskFlags>,
}

impl std::task::Wake for FlagWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.flags.woken.store(true, Ordering::SeqCst);
        self.inner.wake_by_ref();
    }
}

impl Future for Tracked {
    type Output = ();
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        self.flags.woken.store(false, Ordering::SeqCst);
        let waker = std::task::Waker::from(Arc::new(FlagWaker {
            inner: cx.waker().clone(),
            flags: self.flags.clone(),
        }));
        let poll = self
            .future
            .as_mut()
            .poll(&mut std::task::Context::from_waker(&waker));
        if poll.is_ready() {
            self.flags.done.store(true, Ordering::SeqCst);
        }
        poll
    }
}

/// Decrements the running-command count when a command settles or is dropped.
struct CommandGuard<'a>(&'a watch::Sender<usize>);

impl Drop for CommandGuard<'_> {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count = count.saturating_sub(1));
    }
}

/// One request frame: a string or number `id` and a string `method`, with
/// `params` normalized to an object (transport.ts `handleLine`).
pub(crate) fn request_frame(line: &str) -> Option<(Value, String, Map<String, Value>)> {
    let line = query::js_trim(line);
    if line.is_empty() {
        return None;
    }
    let frame: Value = serde_json::from_str(line).ok()?;
    let id = frame.get("id")?;
    if !(id.is_string() || id.is_number()) {
        return None;
    }
    let method = frame.get("method")?.as_str()?.to_owned();
    let params = match frame.get("params") {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    Some((id.clone(), method, params))
}

/// The stdin reader: each read (a `data` event) forwards the complete lines
/// it finished as one chunk, so frames written together are drained
/// together (transport.ts `drainLines`). A final fragment without a newline
/// is never forwarded (`onInputEnd` drops it). Thread policy: the thread
/// touches no host state; it only sends bytes over a channel. Interim: the
/// `offthread::thread` + mailbox form of this reader hung the SDK replay at
/// initialize (reported to thread-policy), so the plain reader stays.
pub(crate) fn pump_input(
    mut reader: impl std::io::Read + Send + 'static,
) -> mpsc::UnboundedReceiver<String> {
    let (lines, input) = mpsc::unbounded_channel::<String>();
    std::thread::spawn(move || {
        let mut chunk = vec![0u8; 64 * 1024];
        let mut pending: Vec<u8> = Vec::new();
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    pending.extend_from_slice(&chunk[..read]);
                    if let Some(end) = pending.iter().rposition(|&byte| byte == b'\n') {
                        let complete: Vec<u8> = pending.drain(..=end).collect();
                        if lines.send(String::from_utf8_lossy(&complete).into_owned()).is_err() {
                            break;
                        }
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    });
    input
}

/// One SDK encoded image block (`{type, data, mimeType, name?}`) as the
/// attachment admission input (`{data, mediaType, name?}`).
fn encoded_image(block: &Value) -> Result<crate::plugins::attachments::EncodedImage, String> {
    if !block["data"].is_string() || block.get("name").is_some_and(|name| !name.is_string()) {
        return Err("SDK encoded images require string data, a supported mimeType and an optional string name".into());
    }
    let mut input = json!({"data": block["data"], "mediaType": block.get("mimeType").cloned().unwrap_or(Value::Null)});
    if let Some(name) = block.get("name") {
        input["name"] = name.clone();
    }
    // The original passes any `mimeType` to `saveImages`, whose batch
    // validation refuses an unaccepted type.
    serde_json::from_value(input).map_err(|_| "Image type is not accepted by this deployment.".to_owned())
}
