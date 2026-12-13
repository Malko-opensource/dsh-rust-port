//! The `tools` service (packages/core/tools registry and execution pipeline):
//! definitions advertised to the model and the handlers that run them come
//! from the same registration.
use super::{AgentRef, Signal};
use crate::plugin_host::events::{waterfall, Next, Waterfall};
use crate::plugin_host::{BoxFuture, Context, Effect, Event, ServiceBridge};
use serde_json::{json, Value};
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
    /// `exec.rootCallId` (ask 52): the model-requested call owning this
    /// execution tree. The port dispatches no nested (program) calls, so
    /// every invocation is its own root.
    pub fn root_call_id(&self) -> &str {
        &self.call_id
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

/// The registry. Registrations are withdrawn with their fiber.
#[derive(Default)]
pub struct Tools {
    entries: Mutex<Vec<Entry>>,
    approval: Mutex<Option<Arc<dyn ToolApproval>>>,
    next: Mutex<u64>,
    revision: Mutex<Option<watch::Sender<u64>>>,
}

impl Tools {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            revision: Mutex::new(Some(watch::channel(0).0)),
            ..Self::default()
        })
    }

    fn bump(&self) {
        if let Some(sender) = self.revision.lock().unwrap().as_ref() {
            sender.send_modify(|revision| *revision += 1);
        }
    }

    /// Observe registration changes.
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
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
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

    /// Current definitions, by name.
    pub fn definitions(&self) -> Vec<ToolDefinition> {
        self.visible(None)
    }

    /// The definitions one agent sees (ask 24): global registrations plus
    /// those scoped to it; a scoped registration shadows a global one of
    /// the same name.
    pub fn definitions_for(&self, agent: &str) -> Vec<ToolDefinition> {
        self.visible(Some(agent))
    }

    fn visible(&self, agent: Option<&str>) -> Vec<ToolDefinition> {
        let entries = self.entries.lock().unwrap();
        let mut out: Vec<ToolDefinition> = Vec::new();
        for entry in entries.iter() {
            match (&entry.receiver, agent) {
                (None, _) => {
                    let shadowed = agent.is_some_and(|agent| {
                        entries.iter().any(|other| {
                            other.receiver.as_deref() == Some(agent)
                                && other.definition.name == entry.definition.name
                        })
                    });
                    if !shadowed {
                        out.push(entry.definition.clone());
                    }
                }
                (Some(own), Some(agent)) if own == agent => out.push(entry.definition.clone()),
                _ => {}
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    fn handler(&self, name: &str, agent: Option<&str>) -> Option<Option<Arc<dyn ToolHandler>>> {
        let entries = self.entries.lock().unwrap();
        let scoped = agent.and_then(|agent| {
            entries.iter().find(|entry| {
                entry.definition.name == name && entry.receiver.as_deref() == Some(agent)
            })
        });
        scoped
            .or_else(|| {
                entries
                    .iter()
                    .find(|entry| entry.definition.name == name && entry.receiver.is_none())
            })
            .map(|entry| entry.handler.clone())
    }

    /// `tools.get(name)?.presentCall?.(args)` for the registration `agent`
    /// sees (a scoped one shadows a global one): `None` when no tool has the
    /// name, it has no handler, or it presents no card.
    pub fn present_call(&self, name: &str, agent: Option<&str>, args: &Value) -> Option<Value> {
        self.handler(name, agent).flatten()?.present_call(args)
    }

    /// Route `PreToolDecision::Ask` through this approval channel.
    pub fn set_approval(&self, approval: Option<Arc<dyn ToolApproval>>) {
        *self.approval.lock().unwrap() = approval;
    }

    fn entry(&self, name: &str, agent: &str) -> Option<Option<Arc<dyn ToolHandler>>> {
        self.handler(name, Some(agent))
    }

    /// Run the tool calls of one assistant message in order, recording each
    /// `tool/call` and its `tool/result`, through the pipeline: pre-execute
    /// policy (and approval) -> `tools/execute` around the body ->
    /// `tools/post-execute` -> `finalizeContent` -> `tools/result`. Queued
    /// `additionalContexts` go to the next step once the batch settles.
    pub async fn execute(
        &self,
        agent: &AgentRef,
        turn: u64,
        step: u64,
        calls: &[Value],
        signal: &Signal,
    ) -> Result<ToolBatchResult, String> {
        crate::debug_assert_host_thread!();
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
            let exec = Arc::new(ToolExecution {
                agent: Some(agent.clone()),
                parent: None,
                root_call_id: call_id.clone(),
                turn,
                step,
                call_id: call_id.clone(),
                name: name.clone(),
                arguments,
                call_seq,
                signal: signal.clone(),
            });
            let entry = self.entry(&name, &agent.id());
            let handler = entry.clone().flatten();
            let outcome = self.run(agent, &exec, entry).await;
            let outcome = match handler
                .as_ref()
                .and_then(|handler| handler.finalize_content(&exec, &outcome))
            {
                Some(content) => ToolOutcome { content, ..outcome },
                None => outcome,
            };
            let ctx = agent.context();
            for listener in ctx.listeners_for::<ToolsResult>(&agent.id()) {
                let call = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    listener(&exec, &outcome)
                }));
                if call.is_err() {
                    ctx.warn(format!(
                        "tool \"{name}\" ({call_id}): tools/result observer failed"
                    ));
                }
            }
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

    /// One call through policy, dispatch and post-execute.
    async fn run(
        &self,
        agent: &AgentRef,
        exec: &Arc<ToolExecution>,
        entry: Option<Option<Arc<dyn ToolHandler>>>,
    ) -> ToolOutcome {
        let fired = |exec: &ToolExecution| *exec.signal.borrow();
        if fired(exec) {
            return aborted_before_dispatch(None);
        }
        let ctx = agent.context();
        let id = agent.id();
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
            Err(error) => return ToolOutcome::failure(error, None),
        };
        let (decision, approval_cancelled) = match gate {
            PreToolDecision::Ask {
                reason,
                display_reason,
            } => match self.ask(exec, reason, display_reason).await {
                Ok(resolved) => resolved,
                // A throwing approval request fails the call (no policy).
                Err(error) => return ToolOutcome::failure(error, None),
            },
            other => (other, false),
        };
        let early = match decision {
            _ if fired(exec) && approval_cancelled => Some(aborted_before_dispatch(None)),
            PreToolDecision::Cancel => Some(aborted_before_dispatch(None)),
            PreToolDecision::Deny { reason, info } => Some(ToolOutcome::failure(reason, info)),
            _ if fired(exec) => Some(aborted_before_dispatch(None)),
            _ => None,
        };
        let result = match early {
            Some(result) => result,
            None => {
                let invoked = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let body_invoked = invoked.clone();
                // Dispatch through `tools/execute` around the body.
                let body_exec = exec.clone();
                let name = exec.name.clone();
                let body: Next<ToolOutcome> = Box::new(move || {
                    Box::pin(async move {
                        if *body_exec.signal.borrow() {
                            return Ok(aborted_before_dispatch(None));
                        }
                        let handler = match entry {
                            Some(Some(handler)) => Some(handler),
                            Some(None) => {
                                return Ok(ToolOutcome::error(format!(
                                    "tool \"{name}\" has no native implementation in this runtime"
                                )))
                            }
                            None => None,
                        };
                        let Some(handler) = handler else {
                            return Ok(ToolOutcome::failure(
                                format!("unknown tool \"{name}\""),
                                Some(ToolErrorInfo {
                                    name: "ToolNotFoundError".into(),
                                    code: "UNKNOWN_TOOL".into(),
                                    reason: None,
                                }),
                            ));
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
                        let result = handler.execute(call).await;
                        Ok(if *body_exec.signal.borrow() && !result.is_error {
                            aborted_after_dispatch(&result)
                        } else {
                            result
                        })
                    })
                });
                let ran = || invoked.load(std::sync::atomic::Ordering::SeqCst);
                let dispatched =
                    match waterfall(ctx.listeners_for::<ToolsExecute>(&id), exec.clone(), body)
                        .await
                    {
                        Ok(result) => result,
                        // A wrapper failure skips post-execute; after the
                        // caller's abort it is that cancellation.
                        Err(error) if fired(exec) => {
                            let code = if ran() {
                                TOOL_ABORTED
                            } else {
                                TOOL_ABORTED_BEFORE_DISPATCH
                            };
                            return ToolOutcome::failure(
                                error,
                                Some(ToolErrorInfo {
                                    name: "AbortError".into(),
                                    code: code.into(),
                                    reason: None,
                                }),
                            );
                        }
                        Err(error) => return ToolOutcome::failure(error, None),
                    };
                if fired(exec) && !dispatched.is_error {
                    // A wrapper that returned without running the body ends
                    // before dispatch.
                    if ran() {
                        aborted_after_dispatch(&dispatched)
                    } else {
                        aborted_before_dispatch(Some(&dispatched))
                    }
                } else {
                    dispatched
                }
            }
        };
        // Post-execute policy.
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
