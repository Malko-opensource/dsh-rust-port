//! The `tools` service (packages/core/tools registry and execution pipeline):
//! definitions advertised to the model and the handlers that run them come
//! from the same registration.
use super::{AgentRef, Signal};
pub use super::tool_step::{
    assemble_for_step, assembling_step, resolve_tool_list, ToolEntry, ToolRoot, ToolStep,
    TOOL_REGISTRY_UNAVAILABLE,
};
use crate::plugin_host::events::{waterfall, Next, Waterfall};
use crate::plugin_host::{BoxFuture, Context, Effect, Event, ServiceBridge};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// The model-facing declaration of one tool.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    /// JSON schema of the arguments.
    pub parameters: Value,
    pub defer_loading: bool,
}

impl ToolDefinition {
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "name": self.name,
            "description": self.description,
            "parameters": self.parameters,
        });
        if self.defer_loading {
            value["deferLoading"] = Value::Bool(true);
        }
        value
    }
}

/// One call of a registered tool.
pub struct ToolInvocation {
    pub agent: AgentRef,
    pub turn: u64,
    pub step: u64,
    pub call_id: String,
    pub name: String,
    pub arguments: Value,
    /// Sequence number of the `tool/call` event.
    pub call_seq: u64,
    pub signal: Signal,
}

impl ToolInvocation {
    /// `exec.rootCallId` (ask 52) of a model-requested call: its own id. A
    /// nested (program) call's root and parent are on the execution a
    /// handler receives through [`ToolHandler::execute_in`].
    pub fn root_call_id(&self) -> &str {
        &self.call_id
    }

    /// The call's cancellation as an `AbortSignal` (`exec.signal`) that
    /// aborts with `reason`. When the call carries its agent's activity
    /// signal it aborts synchronously inside `agent.cancel`, as the
    /// original's `AbortSignal.any` chain does; otherwise it follows the
    /// boolean signal ([`AbortSignal::from_registry`]).
    pub fn abort_signal(&self, reason: &str) -> crate::plugins::shell::signal::AbortSignal {
        use crate::plugins::shell::signal::{AbortReason, AbortSignal};
        let follower = AbortSignal::from_registry(&self.signal, reason);
        match self.agent.activity_signal(&self.signal) {
            Some(activity) => AbortSignal::any(vec![
                AbortSignal::follow(&activity, AbortReason::Other(reason.to_owned())),
                follower,
            ]),
            None => follower,
        }
    }
}

/// `ToolErrorInfo`: the structured identity of a failure (`HarnessError`
/// name and code). Persisted on `tool/result` as `error`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolErrorInfo {
    pub name: String,
    pub code: String,
    /// Raw user-facing detail; kept off the model-facing content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `ToolFailure`: the canonical failure of a call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolFailure {
    /// The message without the `Error: ` envelope.
    pub message: String,
    pub info: Option<ToolErrorInfo>,
}

/// The settled result of one call (`ToolExecutionResult`). Build it with
/// `..ToolOutcome::default()` so later fields do not break callers.
#[derive(Clone, Debug, Default)]
pub struct ToolOutcome {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub meta: Option<Value>,
    /// The execution-local canonical value of a success (MCP
    /// `{content, structuredContent}`, raw resource JSON, ...). Never
    /// written into `tool/result`.
    pub value: Option<Value>,
    /// The failure of an error result: its message and identity. Only
    /// `error.info` is persisted (`tool/result` data `error`).
    pub error: Option<ToolFailure>,
    /// `additionalContexts`: user messages queued for the next step once the
    /// batch settles.
    pub additional_contexts: Vec<Value>,
    /// `concludesTurn`: the loop stops after committing this successful
    /// result's batch.
    pub concludes_turn: bool,
}

impl ToolOutcome {
    /// An error result whose content is `text` as given, with no identity.
    pub fn error(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            content: vec![json!({"type": "text", "text": text})],
            is_error: true,
            error: Some(ToolFailure {
                message: text.strip_prefix("Error: ").unwrap_or(&text).to_owned(),
                info: None,
            }),
            ..Self::default()
        }
    }

    /// `toolErrorResult`: content `Error: <message>` and the failure with
    /// its optional identity.
    pub fn failure(message: impl Into<String>, info: Option<ToolErrorInfo>) -> Self {
        let message = message.into();
        Self {
            content: vec![json!({"type": "text", "text": format!("Error: {message}")})],
            is_error: true,
            error: Some(ToolFailure { message, info }),
            ..Self::default()
        }
    }

    /// A success with its model-facing content and canonical value.
    pub fn success(content: Vec<Value>, value: Value) -> Self {
        Self {
            content,
            value: Some(value),
            ..Self::default()
        }
    }
}

/// `TOOL_ABORTED_BEFORE_DISPATCH`.
pub const TOOL_ABORTED_BEFORE_DISPATCH: &str = "ABORTED_BEFORE_DISPATCH";

pub trait ToolHandler: Send + Sync {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome>;
    /// `ToolDefinition.finalizeContent`: the synchronous last-mile transform
    /// of model-facing content, called exactly once for every settled
    /// outcome of this tool (failures included) right before `tools/result`.
    /// `None` keeps the content.
    fn finalize_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        let _ = (exec, outcome);
        None
    }
    /// `ToolDefinition.presentCall(args)`: the Host card (`ToolCallView`)
    /// of one pending call, or `None` for the generic presentation.
    fn present_call(&self, args: &Value) -> Option<Value> {
        let _ = args;
        None
    }
    /// `ToolDefinition.projectContent(exec, result)`: replace the content of
    /// a result that still receives `tools/post-execute`, before that policy
    /// reads it (`None` keeps it). Called at most once per call.
    fn project_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        let _ = (exec, outcome);
        None
    }
    /// `ToolDefinition.output.schema`: the JSON schema of the success value
    /// (a PTC registry declares it in the program SDK). `None`: undeclared.
    fn output_schema(&self) -> Option<Value> {
        None
    }
    /// `ToolDefinition.isConcurrencySafe(args)`: whether this call may
    /// overlap other concurrency-safe calls. Only `true` is parallel.
    fn is_concurrency_safe(&self, args: &Value) -> bool {
        let _ = args;
        false
    }
    /// The body with its execution context (`execute(args, exec)`): the
    /// execution as policy saw it (nested calls: `parent`, `root_call_id`)
    /// and the model step that admitted it. Defaults to [`Self::execute`].
    fn execute_in(&self, call: ToolInvocation, scope: ToolScope) -> BoxFuture<'static, ToolOutcome> {
        let _ = scope;
        self.execute(call)
    }
}

/// `TOOL_ABORTED`: cancellation superseded the result after the body ran.
pub const TOOL_ABORTED: &str = "ABORTED";

/// One tool execution as policy listeners see it (`ToolExecution`).
pub struct ToolExecution {
    /// The agent on whose behalf the call runs.
    pub agent: Option<AgentRef>,
    /// `exec.parent`: the enclosing execution of a nested (program) call.
    pub parent: Option<String>,
    /// `rootCallId`: the model-requested call owning this execution tree.
    pub root_call_id: String,
    pub turn: u64,
    pub step: u64,
    pub call_id: String,
    pub name: String,
    pub arguments: Value,
    /// Sequence number of the `tool/call` event.
    pub call_seq: u64,
    /// The caller's cancellation.
    pub signal: Signal,
}

/// `PreToolDecision`.
#[derive(Clone, Debug, PartialEq)]
pub enum PreToolDecision {
    Allow,
    /// Fail the call with `Error: <reason>` and the optional identity.
    Deny {
        reason: String,
        info: Option<ToolErrorInfo>,
    },
    /// Settle as aborted before dispatch, without a policy denial.
    Cancel,
    /// Ask the approval channel; only `allowed-once` runs the call.
    Ask {
        reason: Option<String>,
        display_reason: Option<Vec<(String, String)>>,
    },
}

/// `PostToolDecision`.
#[derive(Clone, Debug, PartialEq)]
pub enum PostToolDecision {
    /// Keep the result; `content` replaces its content, `value` its value
    /// (exclusive; a value replaces only a success).
    Accept {
        content: Option<Vec<Value>>,
        value: Option<Value>,
        additional_contexts: Vec<Value>,
    },
    /// Fail the call with this feedback as its content.
    Block {
        feedback: Vec<Value>,
        info: Option<ToolErrorInfo>,
        additional_contexts: Vec<Value>,
    },
}

impl PostToolDecision {
    /// `{ kind: 'accept' }`, the end of the chain.
    pub fn accept() -> Self {
        Self::Accept {
            content: None,
            value: None,
            additional_contexts: Vec::new(),
        }
    }
}

/// The input of `tools/post-execute`: the execution and its result.
pub struct PostExecute {
    pub exec: Arc<ToolExecution>,
    pub result: ToolOutcome,
}

/// `tools/pre-execute` (waterfall, receiver-filtered): decide whether the
/// call runs. The chain ends in `Allow`.
pub struct ToolsPreExecute;
impl Event for ToolsPreExecute {
    const NAME: &'static str = "tools/pre-execute";
    type Listener = Waterfall<ToolExecution, PreToolDecision>;
}

/// `tools/execute` (waterfall, receiver-filtered): wrap the dispatch; the
/// chain ends in the tool body.
pub struct ToolsExecute;
impl Event for ToolsExecute {
    const NAME: &'static str = "tools/execute";
    type Listener = Waterfall<ToolExecution, ToolOutcome>;
}

/// `tools/post-execute` (waterfall, receiver-filtered): accept, replace or
/// block a dispatched result. Pre-dispatch cancellation and pipeline
/// failures bypass it.
pub struct ToolsPostExecute;
impl Event for ToolsPostExecute {
    const NAME: &'static str = "tools/post-execute";
    type Listener = Waterfall<PostExecute, PostToolDecision>;
}

/// `tools/result` (emit, receiver-filtered): the final result of every call,
/// after `finalizeContent`, before `tool/result` is appended.
pub struct ToolsResult;
impl Event for ToolsResult {
    const NAME: &'static str = "tools/result";
    type Listener = dyn Fn(&ToolExecution, &ToolOutcome) + Send + Sync;
}

/// One settled program sub-dispatch about to be logged (`PtcDispatchLog`):
/// the enclosing execution (its agent routes the listeners), the sub-call
/// identity and the rendered content a listener may reshape for the durable
/// `tool/ptc-dispatch` copy only.
pub struct PtcDispatchLog {
    pub exec: Arc<ToolExecution>,
    pub sub_call_id: String,
    pub name: String,
    pub is_error: bool,
    pub content: Vec<Value>,
}

/// `tools/ptc-dispatch-log` (waterfall, receiver-filtered): replace the
/// logged content of one program sub-dispatch; the chain ends in the
/// settled content. A failing listener is contained
/// ([`Tools::shape_dispatch_log`]).
pub struct ToolsPtcDispatchLog;
impl Event for ToolsPtcDispatchLog {
    const NAME: &'static str = "tools/ptc-dispatch-log";
    type Listener = Waterfall<PtcDispatchLog, Vec<Value>>;
}

/// `tool/ptc-dispatch-start` data: a program sub-dispatch started (the
/// scheduler entered its pipeline).
pub fn ptc_dispatch_start_data(exec: &ToolExecution, sub_call_id: &str, name: &str, arguments: &Value) -> Value {
    json!({
        "rootCallId": exec.root_call_id,
        "parentCallId": exec.call_id,
        "subCallId": sub_call_id,
        "name": name,
        "arguments": arguments,
    })
}

/// `tool/ptc-dispatch` data: a started sub-dispatch settled, in
/// `tool/result`'s vocabulary (`content` is the logged copy).
pub fn ptc_dispatch_data(
    exec: &ToolExecution,
    sub_call_id: &str,
    name: &str,
    arguments: &Value,
    result: &ToolOutcome,
    content: Vec<Value>,
) -> Result<Value, String> {
    let mut data = serde_json::Map::new();
    data.insert("rootCallId".into(), exec.root_call_id.clone().into());
    data.insert("parentCallId".into(), exec.call_id.clone().into());
    data.insert("subCallId".into(), sub_call_id.into());
    data.insert("name".into(), name.into());
    data.insert("arguments".into(), arguments.clone());
    data.insert("isError".into(), result.is_error.into());
    if let Some(info) = result.error.as_ref().and_then(|error| error.info.as_ref()) {
        data.insert("error".into(), serde_json::to_value(info).map_err(|error| error.to_string())?);
    }
    data.insert("content".into(), Value::Array(content));
    if let Some(meta) = &result.meta {
        data.insert("meta".into(), meta.clone());
    }
    Ok(Value::Object(data))
}

/// The approval channel `PreToolDecision::Ask` is routed through
/// (`ctx.get('approval')`); set by the permissions package.
pub trait ToolApproval: Send + Sync {
    /// `"allowed-once" | "rejected" | "cancelled" | "unavailable"`; an
    /// `Err` (the request threw) fails the call.
    fn request(
        &self,
        exec: &ToolExecution,
        reason: Option<String>,
        display_reason: Option<Vec<(String, String)>>,
    ) -> BoxFuture<'static, Result<&'static str, String>>;
}

/// The settled batch of one assistant message (`ToolBatchResult`).
#[derive(Default)]
pub struct ToolBatchResult {
    /// A successful result carried `concludesTurn`.
    pub concluded: bool,
}

fn aborted_before_dispatch(prior: Option<&ToolOutcome>) -> ToolOutcome {
    ToolOutcome {
        additional_contexts: prior
            .map(|prior| prior.additional_contexts.clone())
            .unwrap_or_default(),
        ..ToolOutcome::failure(
            "tool call aborted before dispatch",
            Some(ToolErrorInfo {
                name: "AbortError".into(),
                code: TOOL_ABORTED_BEFORE_DISPATCH.into(),
                reason: None,
            }),
        )
    }
}

fn aborted_after_dispatch(prior: &ToolOutcome) -> ToolOutcome {
    ToolOutcome {
        additional_contexts: prior.additional_contexts.clone(),
        ..ToolOutcome::failure(
            "tool call aborted",
            Some(ToolErrorInfo {
                name: "AbortError".into(),
                code: TOOL_ABORTED.into(),
                reason: None,
            }),
        )
    }
}

fn approval_denial(reason: String, code: &str) -> PreToolDecision {
    PreToolDecision::Deny {
        reason,
        info: Some(ToolErrorInfo {
            name: "ApprovalError".into(),
            code: code.into(),
            reason: None,
        }),
    }
}

/// `parseArguments`: JSON text parsed, empty text as `{}`, malformed text
/// kept as the string for tool-owned diagnostics; structured arguments as
/// they are.
fn parse_arguments(raw: &Value) -> Value {
    match raw {
        Value::String(text) if text.is_empty() => json!({}),
        Value::String(text) => serde_json::from_str(text).unwrap_or_else(|_| raw.clone()),
        Value::Null => json!({}),
        other => other.clone(),
    }
}

/// `failureMessageFromContent`: every block, text as is and others as
/// `[<type> content]`; a fallback when that is empty.
fn failure_message(content: &[Value]) -> String {
    let text = content
        .iter()
        .map(|block| match block["type"].as_str() {
            Some("text") => block["text"].as_str().unwrap_or_default().to_owned(),
            other => format!("[{} content]", other.unwrap_or("undefined")),
        })
        .collect::<Vec<_>>()
        .join("\n");
    if text.is_empty() {
        return "tool result blocked by post-execute policy".to_owned();
    }
    text
}

struct Entry {
    id: u64,
    /// The agent this registration is scoped to (`createScope(ctx, agent)`):
    /// visible and callable only for that agent.
    receiver: Option<String>,
    definition: ToolDefinition,
    handler: Option<Arc<dyn ToolHandler>>,
}

/// One `setRoot` selection. An unloaded root stays selected as unavailable,
/// so its scope's calls cannot fall through to another root.
struct RootSelection {
    scope: Option<String>,
    id: u64,
    registry: Option<Rc<dyn ToolRoot>>,
}

thread_local! {
    /// Root selections by `tools` instance. Host state: roots are
    /// runtime-thread objects (thread policy layer C).
    static ROOTS: RefCell<HashMap<u64, Vec<RootSelection>>> = RefCell::new(HashMap::new());
}

/// The root a scope selects (`selectRoot`).
#[derive(Clone)]
enum SelectedRoot {
    /// No selection: the registrations are the entries.
    Native,
    Root(Rc<dyn ToolRoot>),
    Unavailable,
}

thread_local! {
    /// Roots a running batch holds (`execute` settles through the root it
    /// started with, even once it unloads).
    static HELD: RefCell<HashMap<u64, Rc<dyn ToolRoot>>> = RefCell::new(HashMap::new());
}

/// A batch's root, held across awaits without holding the `Rc` itself.
struct HeldRoot {
    key: Option<u64>,
    unavailable: bool,
}

impl HeldRoot {
    fn hold(root: SelectedRoot) -> Self {
        match root {
            SelectedRoot::Native => Self { key: None, unavailable: false },
            SelectedRoot::Unavailable => Self { key: None, unavailable: true },
            SelectedRoot::Root(root) => {
                let key = ToolEntry::mint();
                HELD.with(|held| held.borrow_mut().insert(key, root));
                Self { key: Some(key), unavailable: false }
            }
        }
    }

    fn get(&self) -> SelectedRoot {
        match self.key {
            None if self.unavailable => SelectedRoot::Unavailable,
            None => SelectedRoot::Native,
            Some(key) => HELD
                .with(|held| held.borrow().get(&key).cloned())
                .map_or(SelectedRoot::Unavailable, SelectedRoot::Root),
        }
    }
}

impl Drop for HeldRoot {
    fn drop(&mut self) {
        if let Some(key) = self.key {
            let _ = HELD.try_with(|held| {
                if let Ok(mut held) = held.try_borrow_mut() {
                    held.remove(&key);
                }
            });
        }
    }
}

/// The registry. Registrations are withdrawn with their fiber.
#[derive(Default)]
pub struct Tools {
    entries: Mutex<Vec<Entry>>,
    /// This instance's key in [`ROOTS`].
    instance: std::sync::OnceLock<u64>,
    approval: Mutex<Option<Arc<dyn ToolApproval>>>,
    revision: Mutex<Option<watch::Sender<u64>>>,
}

impl Drop for Tools {
    fn drop(&mut self) {
        if let Some(instance) = self.instance.get().copied() {
            let _ = ROOTS.try_with(|roots| {
                if let Ok(mut roots) = roots.try_borrow_mut() {
                    roots.remove(&instance);
                }
            });
        }
    }
}

/// One call entering the pipeline (`ToolExecutionInput`).
pub struct ToolCall {
    pub agent: AgentRef,
    /// `exec.parent`: the enclosing execution's call id, for a nested
    /// (program) call.
    pub parent: Option<String>,
    /// `rootCallId`; `None` for a model-requested call (its own id).
    pub root_call_id: Option<String>,
    pub turn: u64,
    pub step: u64,
    pub call_id: String,
    pub name: String,
    /// Parsed arguments.
    pub arguments: Value,
    /// Sequence number of the `tool/call` event (a nested call: its
    /// enclosing call's).
    pub call_seq: u64,
    pub signal: Signal,
    /// The model step whose declarations admit the call.
    pub tool_step: Option<Arc<ToolStep>>,
}

/// What a handler sees beside its invocation ([`ToolHandler::execute_in`]):
/// the execution as policy saw it (`parent`, `root_call_id`) and the model
/// step that admitted it (`exec.toolStep`).
pub struct ToolScope {
    pub exec: Arc<ToolExecution>,
    pub tool_step: Option<Arc<ToolStep>>,
}

enum Stage {
    /// Policy allowed the call: around-dispatch and the body come next.
    Dispatch,
    /// A result that still receives post-execute.
    Post(ToolOutcome),
    /// A final result (no post-execute).
    Final(ToolOutcome),
}

/// A call after [`Tools::prepare`] (`ScheduledToolPreparation`), carried
/// through [`Tools::dispatch`] to [`Tools::complete`].
pub struct PreparedCall {
    exec: Arc<ToolExecution>,
    entry: Option<ToolEntry>,
    tool_step: Option<Arc<ToolStep>>,
    invoked: Arc<std::sync::atomic::AtomicBool>,
    stage: Stage,
}

impl PreparedCall {
    pub fn exec(&self) -> &Arc<ToolExecution> {
        &self.exec
    }

    /// Whether the call still runs around-dispatch and its body.
    pub fn dispatches(&self) -> bool {
        matches!(self.stage, Stage::Dispatch)
    }

    /// The staged result before [`Tools::complete`] (`None` while it still
    /// dispatches): a scheduler reads what the body or policy produced.
    pub fn staged(&self) -> Option<&ToolOutcome> {
        match &self.stage {
            Stage::Dispatch => None,
            Stage::Post(result) | Stage::Final(result) => Some(result),
        }
    }
}

/// The scheduling class of a pending call (`ToolExecutionMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    Parallel,
    Exclusive,
}

/// `ToolNotFoundError`: `UNKNOWN_TOOL`, naming the entries the caller can
/// call directly when the name is reachable only through them.
pub fn tool_not_found(name: &str, callable: &[String]) -> ToolOutcome {
    let message = if callable.is_empty() {
        format!("unknown tool \"{name}\"")
    } else {
        format!("unknown tool \"{name}\"; tools you can call directly: {}", callable.join(", "))
    };
    ToolOutcome::failure(
        message,
        Some(ToolErrorInfo {
            name: "ToolNotFoundError".into(),
            code: "UNKNOWN_TOOL".into(),
            reason: None,
        }),
    )
}

/// `executionMode`: only a handler answering exactly `true` is parallel;
/// an unknown tool, one without a handler, or a panicking classifier is
/// exclusive.
pub fn execution_mode(entry: Option<&ToolEntry>, arguments: &Value) -> ExecutionMode {
    let Some(handler) = entry.and_then(|entry| entry.handler.as_ref()) else {
        return ExecutionMode::Exclusive;
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler.is_concurrency_safe(arguments))) {
        Ok(true) => ExecutionMode::Parallel,
        _ => ExecutionMode::Exclusive,
    }
}

impl Tools {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            entries: Mutex::default(),
            instance: std::sync::OnceLock::new(),
            approval: Mutex::default(),
            revision: Mutex::new(Some(watch::channel(0).0)),
        })
    }

    fn bump(&self) {
        if let Some(sender) = self.revision.lock().unwrap().as_ref() {
            sender.send_modify(|revision| *revision += 1);
        }
    }

    /// Observe registration and root changes.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision
            .lock()
            .unwrap()
            .as_ref()
            .expect("tools revision")
            .subscribe()
    }

    /// Register a tool owned by `ctx`'s fiber. A tool without a handler is
    /// advertised but answers every call with an error.
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        definition: ToolDefinition,
        handler: Option<Arc<dyn ToolHandler>>,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        let id = ToolEntry::mint();
        {
            let mut entries = self.entries.lock().unwrap();
            let receiver = ctx.receiver().map(str::to_owned);
            if entries
                .iter()
                .any(|entry| entry.definition.name == definition.name && entry.receiver == receiver)
            {
                return Err(format!(
                    "tool \"{}\" is already registered",
                    definition.name
                ));
            }
            entries.push(Entry {
                id,
                receiver,
                definition,
                handler,
            });
        }
        self.bump();
        let tools = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(tools) = tools.upgrade() {
                tools.entries.lock().unwrap().retain(|entry| entry.id != id);
                tools.bump();
            }
        })
    }

    /// Select `root` as the root registry of `ctx`'s scope (`setRoot`); an
    /// unscoped context selects the root of every scope without its own.
    /// The root reads the registrations through [`Tools::registrations`].
    /// Unloading keeps the selection, unavailable, until another root
    /// replaces it.
    pub fn set_root(self: &Arc<Self>, ctx: &Context, root: Rc<dyn ToolRoot>) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        let scope = ctx.receiver().map(str::to_owned);
        let instance = self.instance();
        if self.with_roots(|roots| {
            roots.iter().any(|selection| selection.scope == scope && selection.registry.is_some())
        }) {
            return Err("Only one root tool registry may be installed in each scope".into());
        }
        // The root's own entries must resolve before it is selected.
        resolve_tool_list(root.entries(scope.as_deref()))?;
        let id = ToolEntry::mint();
        self.with_roots(|roots| {
            roots.retain(|selection| selection.scope != scope);
            roots.push(RootSelection {
                scope,
                id,
                registry: Some(root),
            });
        });
        self.bump();
        let tools = Arc::downgrade(self);
        // Keep an unloaded selection so calls cannot fall through to
        // another root. The disposer runs on the runtime thread.
        let effect = ctx.effect(move || {
            let _ = ROOTS.try_with(|roots| {
                if let Some(selections) = roots.borrow_mut().get_mut(&instance) {
                    for selection in selections.iter_mut() {
                        if selection.id == id {
                            selection.registry = None;
                        }
                    }
                }
            });
            if let Some(tools) = tools.upgrade() {
                tools.bump();
            }
        });
        if effect.is_err() {
            self.with_roots(|roots| roots.retain(|selection| selection.id != id));
            self.bump();
        }
        effect
    }

    fn instance(&self) -> u64 {
        *self.instance.get_or_init(ToolEntry::mint)
    }

    fn with_roots<T>(&self, f: impl FnOnce(&mut Vec<RootSelection>) -> T) -> T {
        let instance = self.instance();
        ROOTS.with(|roots| f(roots.borrow_mut().entry(instance).or_default()))
    }

    fn select(&self, agent: Option<&str>) -> SelectedRoot {
        let Some(instance) = self.instance.get().copied() else {
            return SelectedRoot::Native;
        };
        ROOTS.with(|roots| {
            let roots = roots.borrow();
            let Some(roots) = roots.get(&instance) else {
                return SelectedRoot::Native;
            };
            let scoped = agent.and_then(|agent| roots.iter().find(|selection| selection.scope.as_deref() == Some(agent)));
            match scoped.or_else(|| roots.iter().find(|selection| selection.scope.is_none())) {
                None => SelectedRoot::Native,
                Some(RootSelection { registry: Some(root), .. }) => SelectedRoot::Root(root.clone()),
                Some(_) => SelectedRoot::Unavailable,
            }
        })
    }

    /// The registrations one agent sees, in registration order: global ones
    /// plus those scoped to it; a scoped registration shadows a global one
    /// of the same name. This is what a selected root includes.
    pub fn registrations(&self, agent: Option<&str>) -> Vec<ToolEntry> {
        let entries = self.entries.lock().unwrap();
        let mut out = Vec::new();
        for entry in entries.iter() {
            let visible = match (&entry.receiver, agent) {
                (None, _) => !agent.is_some_and(|agent| {
                    entries.iter().any(|other| {
                        other.receiver.as_deref() == Some(agent)
                            && other.definition.name == entry.definition.name
                    })
                }),
                (Some(own), Some(agent)) => own == agent,
                _ => false,
            };
            if visible {
                out.push(ToolEntry::with_id(entry.id, entry.definition.clone(), entry.handler.clone()));
            }
        }
        out
    }

    fn registered(&self, name: &str, agent: Option<&str>) -> Option<ToolEntry> {
        self.registrations(agent).into_iter().find(|entry| entry.definition.name == name)
    }

    fn root_entries(&self, root: &SelectedRoot, agent: Option<&str>) -> Result<Vec<ToolEntry>, String> {
        match root {
            SelectedRoot::Native => Ok(self.registrations(agent)),
            SelectedRoot::Root(root) => resolve_tool_list(root.entries(agent)),
            SelectedRoot::Unavailable => Err(TOOL_REGISTRY_UNAVAILABLE.into()),
        }
    }

    fn root_entry(&self, root: &SelectedRoot, name: &str, agent: Option<&str>) -> Result<Option<ToolEntry>, String> {
        match root {
            SelectedRoot::Native => Ok(self.registered(name, agent)),
            SelectedRoot::Root(root) => Ok(root.entry(name, agent)),
            SelectedRoot::Unavailable => Err(TOOL_REGISTRY_UNAVAILABLE.into()),
        }
    }

    /// `ctx.tools.getAll(scope)`: the entries of the root `agent` selects.
    pub fn entries_for(&self, agent: Option<&str>) -> Result<Vec<ToolEntry>, String> {
        self.root_entries(&self.select(agent), agent)
    }

    /// `ctx.tools.get(name, scope)`.
    pub fn entry_for(&self, name: &str, agent: Option<&str>) -> Result<Option<ToolEntry>, String> {
        self.root_entry(&self.select(agent), name, agent)
    }

    /// `ToolStep.capture(ctx.tools, agent)`: the entries one model step of
    /// `agent` declares.
    pub fn capture_step(&self, agent: &str) -> Result<Arc<ToolStep>, String> {
        Ok(ToolStep::new(agent, self.entries_for(Some(agent))?))
    }

    /// Current root entries, by name (empty while the root is unavailable).
    pub fn definitions(&self) -> Vec<ToolDefinition> {
        self.visible(None)
    }

    /// The definitions one agent's root offers it (ask 24: with the native
    /// root, global registrations plus those scoped to it, a scoped
    /// registration shadowing a global one of the same name), by name.
    pub fn definitions_for(&self, agent: &str) -> Vec<ToolDefinition> {
        self.visible(Some(agent))
    }

    fn visible(&self, agent: Option<&str>) -> Vec<ToolDefinition> {
        let mut out: Vec<ToolDefinition> = self
            .entries_for(agent)
            .unwrap_or_default()
            .into_iter()
            .map(|entry| entry.definition)
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    /// `tools.get(name)?.presentCall?.(args)` for the entry `agent` sees (a
    /// scoped registration shadows a global one): `None` when no entry has
    /// the name, it has no handler, or it presents no card.
    pub fn present_call(&self, name: &str, agent: Option<&str>, args: &Value) -> Option<Value> {
        self.entry_for(name, agent).ok().flatten()?.handler?.present_call(args)
    }

    /// Route `PreToolDecision::Ask` through this approval channel.
    pub fn set_approval(&self, approval: Option<Arc<dyn ToolApproval>>) {
        *self.approval.lock().unwrap() = approval;
    }

    /// The entry a root batch runs for `name` and, for a registered tool the
    /// root does not offer directly (a program binding), its refusal.
    fn lookup(
        &self,
        root: &SelectedRoot,
        name: &str,
        agent: &str,
        step: Option<&ToolStep>,
    ) -> (Option<ToolEntry>, Option<ToolOutcome>) {
        let current = match self.root_entry(root, name, Some(agent)) {
            Ok(current) => current,
            Err(error) => return (None, Some(ToolOutcome::failure(error, None))),
        };
        if let Some(entry) = current {
            let declared = step.is_none_or(|step| step.declares(&entry));
            return (declared.then_some(entry), None);
        }
        if matches!(root, SelectedRoot::Native) || self.registered(name, Some(agent)).is_none() {
            return (None, None);
        }
        // A step's declarations count only while the batch's root still
        // offers them.
        let callable: Vec<ToolEntry> = match step {
            None => self.root_entries(root, Some(agent)).unwrap_or_default(),
            Some(step) => step
                .declarations()
                .into_iter()
                .filter(|entry| {
                    self.root_entry(root, &entry.definition.name, Some(agent))
                        .ok()
                        .flatten()
                        .is_some_and(|current| current.same(entry))
                })
                .collect(),
        };
        let mut names: Vec<String> = Vec::new();
        for entry in callable {
            if !names.contains(&entry.definition.name) {
                names.push(entry.definition.name);
            }
        }
        (None, Some(tool_not_found(name, &names)))
    }

    /// Run the tool calls of one assistant message in order, recording each
    /// `tool/call` and its `tool/result`, through the pipeline: pre-execute
    /// policy (and approval) -> `tools/execute` around the body ->
    /// `tools/post-execute` -> `finalizeContent` -> `tools/result`. Queued
    /// `additionalContexts` go to the next step once the batch settles.
    /// Calls resolve the root's current entries.
    pub async fn execute(
        &self,
        agent: &AgentRef,
        turn: u64,
        step: u64,
        calls: &[Value],
        signal: &Signal,
    ) -> Result<ToolBatchResult, String> {
        self.execute_step(agent, turn, step, calls, signal, None).await
    }

    /// [`Tools::execute`] for one model step: a call runs only the exact
    /// entry `tool_step` declared, and the root `agent` selects at the start
    /// settles the whole batch.
    pub async fn execute_step(
        &self,
        agent: &AgentRef,
        turn: u64,
        step: u64,
        calls: &[Value],
        signal: &Signal,
        tool_step: Option<Arc<ToolStep>>,
    ) -> Result<ToolBatchResult, String> {
        crate::debug_assert_host_thread!();
        let id = agent.id();
        let root = HeldRoot::hold(self.select(Some(&id)));
        if root.unavailable {
            return Err(TOOL_REGISTRY_UNAVAILABLE.into());
        }
        let mut contexts = Vec::new();
        let mut batch = ToolBatchResult::default();
        for call in calls {
            let call_id = call["id"].as_str().unwrap_or_default().to_owned();
            let name = call["name"].as_str().unwrap_or_default().to_owned();
            // tool/call keeps the model's raw arguments; policy and the
            // body see them parsed (`parseArguments`).
            let raw_arguments = call.get("arguments").cloned().unwrap_or(Value::Null);
            let arguments = parse_arguments(&raw_arguments);
            let call_seq = agent.append(
                "tool/call",
                json!({"turn": turn, "step": step, "callId": call_id, "name": name, "arguments": raw_arguments}),
                None,
                false,
            )?;
            if *signal.borrow() {
                // A call the aborted batch never started (`settlement.skip`):
                // only its synthetic result is recorded.
                let skipped = aborted_before_dispatch(None);
                let message = json!({
                    "role": "tool",
                    "source": {"kind": "tool", "callId": call_id},
                    "toolCallId": call_id,
                    "content": skipped.content,
                    "isError": true,
                    "id": uuid::Uuid::new_v4().to_string(),
                });
                let mut data = json!({"turn": turn, "step": step, "message": message});
                if let Some(info) = skipped.error.as_ref().and_then(|error| error.info.as_ref()) {
                    data["error"] =
                        serde_json::to_value(info).map_err(|error| error.to_string())?;
                }
                agent.append("tool/result", data, Some(vec![call_seq]), true)?;
                continue;
            }
            // A failing root lookup fails only this call, before policy.
            let (entry, refusal) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.lookup(&root.get(), &name, &id, tool_step.as_deref())
            }))
            .unwrap_or_else(|_| {
                let failure = format!("tool \"{name}\" lookup failed in the root tool registry");
                (None, Some(ToolOutcome::failure(failure, None)))
            });
            let prepared = self
                .prepare(
                    ToolCall {
                        agent: agent.clone(),
                        parent: None,
                        root_call_id: None,
                        turn,
                        step,
                        call_id: call_id.clone(),
                        name: name.clone(),
                        arguments,
                        call_seq,
                        signal: signal.clone(),
                        tool_step: tool_step.clone(),
                    },
                    entry,
                    refusal,
                )
                .await;
            let prepared = self.dispatch(prepared).await;
            let outcome = self.complete(prepared).await;
            let message = json!({
                "role": "tool",
                "source": {"kind": "tool", "callId": call_id},
                "toolCallId": call_id,
                "content": outcome.content,
                "isError": outcome.is_error,
                "id": uuid::Uuid::new_v4().to_string(),
            });
            let mut data = json!({"turn": turn, "step": step, "message": message});
            if let Some(info) = outcome.error.as_ref().and_then(|error| error.info.as_ref()) {
                data["error"] = serde_json::to_value(info).map_err(|error| error.to_string())?;
            }
            if let Some(meta) = &outcome.meta {
                data["meta"] = meta.clone();
            }
            agent.append("tool/result", data, Some(vec![call_seq]), true)?;
            batch.concluded |= outcome.concludes_turn && !outcome.is_error;
            contexts.extend(outcome.additional_contexts);
        }
        for context in contexts {
            agent.inject(context)?;
        }
        Ok(batch)
    }

    /// The ordered first stage (`prepare`): a refused call settles before
    /// policy; otherwise `tools/pre-execute` (and approval) decides whether
    /// the call dispatches. `entry` is the definition the caller's source
    /// resolved (`None`: unknown, failing at dispatch after policy).
    pub async fn prepare(&self, call: ToolCall, entry: Option<ToolEntry>, refusal: Option<ToolOutcome>) -> PreparedCall {
        let fired = |exec: &ToolExecution| *exec.signal.borrow();
        let exec = Arc::new(ToolExecution {
            agent: Some(call.agent.clone()),
            parent: call.parent,
            root_call_id: call.root_call_id.unwrap_or_else(|| call.call_id.clone()),
            turn: call.turn,
            step: call.step,
            call_id: call.call_id,
            name: call.name,
            arguments: call.arguments,
            call_seq: call.call_seq,
            signal: call.signal,
        });
        let prepared = |entry: Option<ToolEntry>, stage: Stage| PreparedCall {
            exec: exec.clone(),
            entry,
            tool_step: call.tool_step.clone(),
            invoked: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            stage,
        };
        if let Some(refused) = refusal {
            // A refused call carries no definition; cancellation wins.
            let result = if fired(&exec) { aborted_before_dispatch(None) } else { refused };
            return prepared(None, Stage::Final(result));
        }
        if fired(&exec) {
            return prepared(entry, Stage::Final(aborted_before_dispatch(None)));
        }
        let ctx = call.agent.context();
        let id = call.agent.id();
        // Policy.
        let inner: Next<PreToolDecision> =
            Box::new(|| Box::pin(async { Ok(PreToolDecision::Allow) }));
        let gate = match waterfall(
            ctx.listeners_for::<ToolsPreExecute>(&id),
            exec.clone(),
            inner,
        )
        .await
        {
            Ok(gate) => gate,
            Err(error) => return prepared(entry, Stage::Final(ToolOutcome::failure(error, None))),
        };
        let (decision, approval_cancelled) = match gate {
            PreToolDecision::Ask {
                reason,
                display_reason,
            } => match self.ask(&exec, reason, display_reason).await {
                Ok(resolved) => resolved,
                // A throwing approval request fails the call (no policy).
                Err(error) => return prepared(entry, Stage::Final(ToolOutcome::failure(error, None))),
            },
            other => (other, false),
        };
        let early = match decision {
            _ if fired(&exec) && approval_cancelled => Some(aborted_before_dispatch(None)),
            PreToolDecision::Cancel => Some(aborted_before_dispatch(None)),
            PreToolDecision::Deny { reason, info } => Some(ToolOutcome::failure(reason, info)),
            _ if fired(&exec) => Some(aborted_before_dispatch(None)),
            _ => None,
        };
        match early {
            Some(result) => prepared(entry, Stage::Post(result)),
            None => prepared(entry, Stage::Dispatch),
        }
    }

    /// The concurrent stage (`dispatch`): `tools/execute` around the body.
    /// A call that does not dispatch passes through unchanged.
    pub async fn dispatch(&self, mut prepared: PreparedCall) -> PreparedCall {
        if !prepared.dispatches() {
            return prepared;
        }
        let exec = prepared.exec.clone();
        let fired = |exec: &ToolExecution| *exec.signal.borrow();
        let agent = exec.agent.clone().expect("agent call");
        let ctx = agent.context();
        let id = agent.id();
        let invoked = prepared.invoked.clone();
        let body_invoked = invoked.clone();
        // Dispatch through `tools/execute` around the body.
        let body_exec = exec.clone();
        let name = exec.name.clone();
        let entry = prepared.entry.clone();
        let tool_step = prepared.tool_step.clone();
        let body: Next<ToolOutcome> = Box::new(move || {
            Box::pin(async move {
                if *body_exec.signal.borrow() {
                    return Ok(aborted_before_dispatch(None));
                }
                let Some(entry) = entry else {
                    return Ok(tool_not_found(&name, &[]));
                };
                let Some(handler) = entry.handler else {
                    return Ok(ToolOutcome::error(format!(
                        "tool \"{name}\" has no native implementation in this runtime"
                    )));
                };
                let call = ToolInvocation {
                    agent: body_exec.agent.clone().expect("agent call"),
                    turn: body_exec.turn,
                    step: body_exec.step,
                    call_id: body_exec.call_id.clone(),
                    name: body_exec.name.clone(),
                    arguments: body_exec.arguments.clone(),
                    call_seq: body_exec.call_seq,
                    signal: body_exec.signal.clone(),
                };
                body_invoked.store(true, std::sync::atomic::Ordering::SeqCst);
                let scope = ToolScope {
                    exec: body_exec.clone(),
                    tool_step,
                };
                let result = handler.execute_in(call, scope).await;
                Ok(if *body_exec.signal.borrow() && !result.is_error {
                    aborted_after_dispatch(&result)
                } else {
                    result
                })
            })
        });
        let ran = || invoked.load(std::sync::atomic::Ordering::SeqCst);
        let dispatched =
            match waterfall(ctx.listeners_for::<ToolsExecute>(&id), exec.clone(), body).await {
                Ok(result) => result,
                // A wrapper failure skips post-execute; after the caller's
                // abort it is that cancellation.
                Err(error) if fired(&exec) => {
                    let code = if ran() {
                        TOOL_ABORTED
                    } else {
                        TOOL_ABORTED_BEFORE_DISPATCH
                    };
                    prepared.stage = Stage::Final(ToolOutcome::failure(
                        error,
                        Some(ToolErrorInfo {
                            name: "AbortError".into(),
                            code: code.into(),
                            reason: None,
                        }),
                    ));
                    return prepared;
                }
                Err(error) => {
                    prepared.stage = Stage::Final(ToolOutcome::failure(error, None));
                    return prepared;
                }
            };
        let result = if fired(&exec) && !dispatched.is_error {
            // A wrapper that returned without running the body ends before
            // dispatch.
            if ran() {
                aborted_after_dispatch(&dispatched)
            } else {
                aborted_before_dispatch(Some(&dispatched))
            }
        } else {
            dispatched
        };
        prepared.stage = Stage::Post(result);
        prepared
    }

    /// The ordered last stage (`complete`): `tools/post-execute` when the
    /// result still needs it, then `finalizeContent` and `tools/result`.
    /// A call still waiting for dispatch is dispatched first.
    pub async fn complete(&self, prepared: PreparedCall) -> ToolOutcome {
        let prepared = if prepared.dispatches() { self.dispatch(prepared).await } else { prepared };
        let PreparedCall { exec, entry, stage, .. } = prepared;
        let handler = entry.and_then(|entry| entry.handler);
        let result = match stage {
            Stage::Final(result) => result,
            Stage::Post(result) => {
                // `projectContent` reshapes the content post-execute reads;
                // a failing projector skips post-execute.
                match handler.as_ref().map(|handler| {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler.project_content(&exec, &result)))
                }) {
                    Some(Err(_)) => ToolOutcome::failure(format!("tool \"{}\" content projection failed", exec.name), None),
                    Some(Ok(Some(content))) => self.post_execute(&exec, ToolOutcome { content, ..result }).await,
                    _ => self.post_execute(&exec, result).await,
                }
            }
            Stage::Dispatch => unreachable!("dispatched above"),
        };
        let outcome = match handler
            .as_ref()
            .and_then(|handler| handler.finalize_content(&exec, &result))
        {
            Some(content) => ToolOutcome { content, ..result },
            None => result,
        };
        let agent = exec.agent.clone().expect("agent call");
        let ctx = agent.context();
        for listener in ctx.listeners_for::<ToolsResult>(&agent.id()) {
            let call = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                listener(&exec, &outcome)
            }));
            if call.is_err() {
                ctx.warn(format!(
                    "tool \"{}\" ({}): tools/result observer failed",
                    exec.name, exec.call_id
                ));
            }
        }
        outcome
    }

    /// Post-execute policy over a dispatched (or pre-dispatch policy) result.
    async fn post_execute(&self, exec: &Arc<ToolExecution>, result: ToolOutcome) -> ToolOutcome {
        let fired = |exec: &ToolExecution| *exec.signal.borrow();
        let agent = exec.agent.clone().expect("agent call");
        let ctx = agent.context();
        let id = agent.id();
        let input = Arc::new(PostExecute {
            exec: exec.clone(),
            result: result.clone(),
        });
        let inner: Next<PostToolDecision> =
            Box::new(|| Box::pin(async { Ok(PostToolDecision::accept()) }));
        let decision =
            match waterfall(ctx.listeners_for::<ToolsPostExecute>(&id), input, inner).await {
                Ok(decision) => decision,
                Err(error) => return ToolOutcome::failure(error, None),
            };
        let post = match decision {
            PostToolDecision::Block {
                feedback,
                info,
                additional_contexts,
            } => {
                let message = failure_message(&feedback);
                ToolOutcome {
                    content: feedback,
                    is_error: true,
                    error: Some(ToolFailure { message, info }),
                    additional_contexts,
                    ..ToolOutcome::default()
                }
            }
            PostToolDecision::Accept {
                content: Some(_),
                value: Some(_),
                ..
            } => {
                return ToolOutcome::failure(
                    "tools/post-execute accept decision cannot replace both value and content",
                    None,
                );
            }
            PostToolDecision::Accept { value: Some(_), .. } if result.is_error => {
                return ToolOutcome::failure(
                    "tools/post-execute cannot replace the value of a failed result",
                    None,
                );
            }
            PostToolDecision::Accept {
                content,
                value,
                additional_contexts,
            } => {
                let mut contexts = result.additional_contexts.clone();
                contexts.extend(additional_contexts);
                let mut next = result.clone();
                if let Some(content) = content {
                    next.content = content;
                }
                if let Some(value) = value {
                    // Without an output renderer the value replaces only the
                    // canonical value; its content stays as rendered.
                    next.value = Some(value);
                }
                next.additional_contexts = contexts;
                next
            }
        };
        if fired(exec) && !post.is_error {
            aborted_after_dispatch(&post)
        } else {
            post
        }
    }

    /// `ctx.waterfall(scope, 'tools/ptc-dispatch-log', …)` with the
    /// original's containment: a failing listener logs the settled content
    /// unchanged and warns.
    pub async fn shape_dispatch_log(&self, dispatch: PtcDispatchLog) -> Vec<Value> {
        let Some(agent) = dispatch.exec.agent.clone() else {
            return dispatch.content;
        };
        let ctx = agent.context();
        let content = dispatch.content.clone();
        let name = dispatch.name.clone();
        let inner: Next<Vec<Value>> = Box::new(move || Box::pin(async move { Ok(content) }));
        let fallback = dispatch.content.clone();
        match waterfall(ctx.listeners_for::<ToolsPtcDispatchLog>(&agent.id()), Arc::new(dispatch), inner).await {
            Ok(content) => content,
            Err(error) => {
                ctx.warn(format!(
                    "tools: ptc-dispatch-log listener failed for {name}: {error}; logging the original settled content"
                ));
                fallback
            }
        }
    }

    async fn ask(
        &self,
        exec: &ToolExecution,
        reason: Option<String>,
        display_reason: Option<Vec<(String, String)>>,
    ) -> Result<(PreToolDecision, bool), String> {
        let approval = self.approval.lock().unwrap().clone();
        let name = &exec.name;
        let Some(approval) = approval else {
            let reason = reason.unwrap_or_else(|| {
                format!("tool \"{name}\" requires approval (not yet supported)")
            });
            return Ok((approval_denial(reason, "APPROVAL_UNAVAILABLE"), false));
        };
        if exec.agent.is_none() {
            return Ok((
                approval_denial(
                    format!("tool \"{name}\" requires approval, but the call has no agent to route it through"),
                    "APPROVAL_UNAVAILABLE",
                ),
                false,
            ));
        }
        Ok(
            match approval.request(exec, reason, display_reason).await? {
                "allowed-once" => (PreToolDecision::Allow, false),
                "rejected" => (
                    approval_denial(
                        format!("the user rejected tool \"{name}\""),
                        "APPROVAL_REJECTED",
                    ),
                    false,
                ),
                "cancelled" => (
                    approval_denial(
                        format!("approval for tool \"{name}\" was cancelled"),
                        "APPROVAL_CANCELLED",
                    ),
                    true,
                ),
                _ => (
                    approval_denial(
                        format!(
                        "tool \"{name}\" requires approval, but no approval channel is available"
                    ),
                        "APPROVAL_UNAVAILABLE",
                    ),
                    false,
                ),
            },
        )
    }
}

impl ServiceBridge for Tools {}

#[cfg(test)]
mod pure_tests {
    use super::*;

    struct Card(&'static str);
    impl ToolHandler for Card {
        fn execute(&self, _call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
            Box::pin(async { ToolOutcome::error("unused") })
        }
        fn present_call(&self, args: &Value) -> Option<Value> {
            Some(json!({"card": "generic", "title": self.0, "rawInput": args}))
        }
    }
    struct Plain;
    impl ToolHandler for Plain {
        fn execute(&self, _call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
            Box::pin(async { ToolOutcome::error("unused") })
        }
    }

    fn definition(name: &str) -> ToolDefinition {
        ToolDefinition { name: name.into(), description: String::new(), parameters: json!({}), defer_loading: false }
    }

    /// Ask B7: `tools.get(name)?.presentCall?.(args)`: the card of the
    /// registration the agent sees; none without the method, the handler or
    /// the tool; withdrawn with its fiber.
    #[test]
    fn present_call_reads_the_visible_registration() {
        use crate::plugin_host::context::Scope;
        use crate::plugin_host::{Root, RootFacts};
        let ctx = Root::new(RootFacts {
            home: std::env::temp_dir(),
            cwd: "/".into(),
            env: Default::default(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        });
        let tools = Tools::new();
        tools.register(&ctx, definition("card"), Some(Arc::new(Card("global")))).unwrap();
        tools.register(&ctx, definition("plain"), Some(Arc::new(Plain))).unwrap();
        tools.register(&ctx, definition("bare"), None).unwrap();
        struct Scoped;
        impl crate::plugin_host::fiber::Plugin for Scoped {
            fn name(&self) -> &str {
                "scoped"
            }
            fn apply(&self, _ctx: &crate::plugin_host::Context, _config: Value) -> Result<(), String> {
                Ok(())
            }
        }
        let fiber = ctx
            .plugin(Arc::new(Scoped), Value::Null, Scope { receiver: Some("a1".into()), ..Scope::default() })
            .unwrap();
        let scoped = ctx.for_fiber(fiber);
        tools.register(&scoped, definition("card"), Some(Arc::new(Card("scoped")))).unwrap();
        let args = json!({"x": 1});
        assert_eq!(tools.present_call("card", None, &args), Some(json!({"card": "generic", "title": "global", "rawInput": {"x": 1}})));
        assert_eq!(tools.present_call("card", Some("a1"), &args).unwrap()["title"], "scoped");
        assert_eq!(tools.present_call("card", Some("a2"), &args).unwrap()["title"], "global");
        assert_eq!(tools.present_call("plain", None, &args), None);
        assert_eq!(tools.present_call("bare", None, &args), None);
        assert_eq!(tools.present_call("missing", None, &args), None);
    }

    /// spine6 1 and 5: `parseArguments` and `failureMessageFromContent`.
    #[test]
    fn arguments_parse_and_blocked_messages_render_like_the_original() {
        assert_eq!(parse_arguments(&json!("{\"a\":1}")), json!({"a": 1}));
        assert_eq!(parse_arguments(&json!("")), json!({}));
        assert_eq!(parse_arguments(&json!("{oops")), json!("{oops"));
        assert_eq!(parse_arguments(&json!({"b": 2})), json!({"b": 2}));
        let content = vec![
            json!({"type": "text", "text": "Error: no"}),
            json!({"type": "image", "data": "x"}),
        ];
        assert_eq!(failure_message(&content), "Error: no\n[image content]");
        assert_eq!(
            failure_message(&[]),
            "tool result blocked by post-execute policy"
        );
    }
}
