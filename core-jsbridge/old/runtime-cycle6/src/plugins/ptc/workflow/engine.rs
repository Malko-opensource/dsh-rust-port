//! `@deepseek-ai/dsh-workflow-ptc` (packages/workflow/workflow-ptc): workflow
//! orchestration through the shared sandboxed Node PTC executor
//! (`index.ts` `PtcWorkflowEngine`, `host.ts` `PtcWorkflowRun`, `meta.ts`).
//!
//! The script runs inside the PTC child as the original's own guest
//! (`resources/workflow-ptc-guest.js`, the generated `WORKFLOW_GUEST_SOURCE`),
//! which supplies `agent()`/`parallel()`/`pipeline()`/`phase()`/`log()` and
//! calls back through the `workflowHost` bindings ported here. Children are
//! started through the ported subagent family (`subagents.startActivation`).
use super::{
    emit_contained, StartError, StopReason, WorkflowAgentEndEvent, WorkflowAgentInfo, WorkflowAgentStartEvent, WorkflowEndEvent,
    WorkflowEngine, WorkflowEngineHandle, WorkflowError, WorkflowErrorCode, WorkflowLogEvent, WorkflowPhaseEvent, WorkflowResult,
    WorkflowRun, WorkflowRunInfo, WorkflowStartEvent, WorkflowStartRequest,
};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::{SandboxExecutionPolicy, SandboxMode};
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use crate::plugins::ptc::node::policy::Latch;
use crate::plugins::ptc::seam::{
    ptc_runtime, PtcBindingFunction, PtcBindingNamespace, PtcProgramFormat, PtcResolution, PtcRunRequest, PtcRuntimeHandle,
};
use crate::plugins::shell::signal::{AbortController, AbortReason, AbortSignal};
use crate::plugins::subagent::manager::ActivationSpec;
use crate::plugins::subagent::activation::Delivery;
use crate::plugins::subagent::service::SubagentRuntime;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

/// The guest transported into the PTC runtime (`WORKFLOW_GUEST_SOURCE`).
pub const WORKFLOW_GUEST_SOURCE: &str = include_str!("../../../../resources/workflow-ptc-guest.js");

/// Resolved plugin config.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub provider: String,
    pub max_concurrent_agents: u64,
    pub max_total_agents: u64,
    pub max_items_per_call: u64,
    pub sync_timeout_ms: u64,
}

fn natural(config: &Value, key: &str, default: u64, min: u64) -> Result<u64, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => {
            let n = value.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0).ok_or_else(|| format!("expected nonnegative integer but got {value}"))?;
            if (n as u64) < min {
                return Err(format!("expected integer >= {min} but got {value}"));
            }
            Ok(n as u64)
        }
    }
}

impl Config {
    pub fn parse(config: &Value) -> Result<Self, String> {
        Ok(Self {
            provider: match config.get("provider") {
                None | Some(Value::Null) => "spawn".into(),
                Some(Value::String(provider)) => provider.clone(),
                Some(other) => return Err(format!("expected string but got {other}")),
            },
            max_concurrent_agents: natural(config, "maxConcurrentAgents", 0, 0)?,
            max_total_agents: natural(config, "maxTotalAgents", 1000, 1)?,
            max_items_per_call: natural(config, "maxItemsPerCall", 4096, 1)?,
            sync_timeout_ms: natural(config, "syncTimeoutMs", 5000, 1)?,
        })
    }
}

fn is_string(value: Option<&Value>) -> bool {
    matches!(value, Some(Value::String(_)))
}

/// `validateMeta(value)`: the validated meta, or `META_INVALID` with every violation.
pub fn validate_meta(meta: &Value) -> Result<Value, WorkflowError> {
    let invalid = |violations: Vec<String>| WorkflowError::new(format!("invalid meta: {}", violations.join("; ")), WorkflowErrorCode::MetaInvalid);
    let Some(record) = meta.as_object() else { return Err(invalid(vec!["meta must be an object".into()])) };
    let mut violations = Vec::new();
    for key in record.keys() {
        if !["name", "description", "whenToUse", "phases"].contains(&key.as_str()) {
            violations.push(format!("meta.{key} is not a recognized field (name/description/whenToUse/phases)"));
        }
    }
    let nonempty = |key: &str| record.get(key).and_then(Value::as_str).is_some_and(|s| !s.is_empty());
    if !nonempty("name") {
        violations.push("meta.name must be a non-empty string".into());
    }
    if !nonempty("description") {
        violations.push("meta.description must be a non-empty string".into());
    }
    if record.get("whenToUse").is_some() && !is_string(record.get("whenToUse")) {
        violations.push("meta.whenToUse must be a string".into());
    }
    let mut phases = Vec::new();
    if let Some(value) = record.get("phases") {
        match value.as_array() {
            None => violations.push("meta.phases must be an array".into()),
            Some(items) => {
                for (index, phase) in items.iter().enumerate() {
                    let Some(entry) = phase.as_object() else {
                        violations.push(format!("meta.phases[{index}] must be an object"));
                        continue;
                    };
                    for key in entry.keys() {
                        if !["title", "detail", "provider", "model"].contains(&key.as_str()) {
                            violations.push(format!("meta.phases[{index}].{key} is not a recognized field"));
                        }
                    }
                    if !entry.get("title").and_then(Value::as_str).is_some_and(|s| !s.is_empty()) {
                        violations.push(format!("meta.phases[{index}].title must be a non-empty string"));
                    }
                    for key in ["detail", "provider", "model"] {
                        if entry.get(key).is_some() && !is_string(entry.get(key)) {
                            violations.push(format!("meta.phases[{index}].{key} must be a string"));
                        }
                    }
                    if violations.is_empty() {
                        let mut out = Map::new();
                        out.insert("title".into(), entry["title"].clone());
                        for key in ["detail", "provider", "model"] {
                            if let Some(value) = entry.get(key) {
                                out.insert(key.into(), value.clone());
                            }
                        }
                        phases.push(Value::Object(out));
                    }
                }
            }
        }
    }
    if !violations.is_empty() {
        return Err(invalid(violations));
    }
    let mut out = Map::new();
    out.insert("name".into(), record["name"].clone());
    out.insert("description".into(), record["description"].clone());
    if let Some(when) = record.get("whenToUse") {
        out.insert("whenToUse".into(), when.clone());
    }
    if record.contains_key("phases") {
        out.insert("phases".into(), Value::Array(phases));
    }
    Ok(Value::Object(out))
}

/// `META_STATEMENT` (`/^\s*export\s+const\s+meta\b/`).
fn has_meta_statement(body: &str) -> bool {
    let rest = body.trim_start();
    let Some(rest) = rest.strip_prefix("export") else { return false };
    if !rest.starts_with(char::is_whitespace) {
        return false;
    }
    let Some(rest) = rest.trim_start().strip_prefix("const") else { return false };
    if !rest.starts_with(char::is_whitespace) {
        return false;
    }
    let Some(rest) = rest.trim_start().strip_prefix("meta") else { return false };
    !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
}

/// `assertBodyParses(body, name)`.
pub async fn assert_body_parses(body: &str, name: &str) -> Result<(), StartError> {
    if has_meta_statement(body) {
        return Err(StartError::Workflow(WorkflowError::new(
            "workflow meta rides the `meta` request field, not the script: remove the `export const meta = {...}` statement from the body",
            WorkflowErrorCode::ScriptParse,
        )));
    }
    let source = format!("(async () => {{\n{body}\n}})()");
    match crate::plugins::ptc::node::carrier::compile_script(source, format!("workflow:{name}")).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(StartError::Workflow(WorkflowError::new(
            format!("workflow script does not parse: {error}"),
            WorkflowErrorCode::ScriptParse,
        ))),
        Err(host) => Err(StartError::Other { name: "Error".into(), message: host }),
    }
}

/// `encodeURIComponent`.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The program each format runs (`PROGRAM` and its wrappers in `drive()`).
pub fn program_for(format: PtcProgramFormat) -> String {
    let url = format!("data:text/javascript,{}", encode_uri_component(WORKFLOW_GUEST_SOURCE));
    let program = format!(
        "const {{ runWorkflowGuest }} = await import({}); return await runWorkflowGuest(workflowHost);",
        serde_json::to_string(&url).expect("url")
    );
    match format {
        PtcProgramFormat::FunctionBody => program,
        PtcProgramFormat::Repl | PtcProgramFormat::ScopedRepl => format!("await (async () => {{\n{program}\n}})()"),
        PtcProgramFormat::Script => format!("(async () => {{\n{program}\n}})()"),
    }
}

/// One `agent()` child request as the run hands it to the subagent seam.
pub struct ChildStart {
    pub provider: String,
    pub label: String,
    pub signal: crate::plugin_host::registries::Signal,
    pub cwd: String,
    pub prompt: String,
    pub parent: AgentRef,
    pub agent_provider: Option<String>,
    pub agent_model: Option<String>,
    pub output_schema: Option<Value>,
}

/// A started child (`SubagentActivation`): its id, its result as
/// `{ output, stopReason, structured? }`, and its disposal.
#[derive(Clone)]
pub struct ChildHandle {
    pub child_id: String,
    pub result: Arc<dyn Fn() -> BoxFuture<'static, Result<Value, String>> + Send + Sync>,
    pub dispose: Arc<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>,
}

/// `subagents.startActivation` and `subagents.getProvider`, as the run uses them.
pub trait Children: Send + Sync {
    fn has_provider(&self, name: &str) -> bool;
    fn start(&self, request: ChildStart) -> BoxFuture<'static, Result<ChildHandle, String>>;
}

/// The engine's host services (`subagents`, `ptcRuntime`, `sandboxPolicy`,
/// `workingDirectory`), so tests can stand in for them.
pub trait EngineHost: Send + Sync {
    fn runtime(&self) -> Option<PtcRuntimeHandle>;
    fn children(&self) -> Option<Arc<dyn Children>>;
    /// `sandboxPolicy.resolve({ session: parent.session })`.
    fn policy(&self, parent: &AgentRef) -> Result<SandboxExecutionPolicy, StartError>;
    /// `workingDirectory.ensure(parent, signal)`.
    fn ensure_cwd(&self, parent: &AgentRef, signal: crate::plugin_host::registries::Signal) -> BoxFuture<'static, Result<String, String>>;
}

struct ContextHost(Context);

impl EngineHost for ContextHost {
    fn runtime(&self) -> Option<PtcRuntimeHandle> {
        ptc_runtime(&self.0)
    }
    fn children(&self) -> Option<Arc<dyn Children>> {
        self.0.get::<SubagentRuntime>("subagents").map(|runtime| Arc::new(SubagentChildren(runtime)) as Arc<dyn Children>)
    }
    fn policy(&self, parent: &AgentRef) -> Result<SandboxExecutionPolicy, StartError> {
        let service = self.0.get::<SandboxPolicyService>("sandboxPolicy").ok_or_else(|| StartError::Other {
            name: "Error".into(),
            message: "the sandboxPolicy service is unavailable".into(),
        })?;
        service.resolve(Some(parent), None).map_err(|error| StartError::Other { name: error.name.into(), message: error.message })
    }
    fn ensure_cwd(&self, parent: &AgentRef, signal: crate::plugin_host::registries::Signal) -> BoxFuture<'static, Result<String, String>> {
        let service = working_directory(&self.0);
        let parent = parent.clone();
        Box::pin(async move {
            match service {
                Some(service) => service.ensure(&parent, Some(signal)).await,
                None => Err("the workingDirectory service is unavailable".into()),
            }
        })
    }
}

/// The ported subagent family behind [`Children`].
pub struct SubagentChildren(pub Arc<SubagentRuntime>);

impl Children for SubagentChildren {
    fn has_provider(&self, name: &str) -> bool {
        self.0.get_provider(name).is_some()
    }
    fn start(&self, request: ChildStart) -> BoxFuture<'static, Result<ChildHandle, String>> {
        let runtime = self.0.clone();
        Box::pin(async move {
            let parent = runtime.host().agent(&request.parent.id()).ok_or_else(|| "workflow parent agent is not live".to_owned())?;
            let agent_options = (request.agent_provider.is_some() || request.agent_model.is_some()).then(|| {
                crate::plugins::subagent::types::AgentOptions {
                    provider: request.agent_provider,
                    model: request.agent_model,
                    reasoning_effort: None,
                    max_tokens: None,
                    subagent_depth: None,
                }
            });
            let receipt = runtime
                .start_activation(ActivationSpec {
                    provider: request.provider,
                    label: request.label,
                    name: None,
                    child_id: None,
                    signal: request.signal,
                    delivery: Delivery::Caller,
                    cwd: Some(request.cwd),
                    agent_preset: None,
                    prompt: vec![json!({"type": "text", "text": request.prompt})],
                    parent,
                    agent_options,
                    output_schema: request.output_schema,
                    max_depth: None,
                })
                .await
                .map_err(|failure| failure.message())?;
            let settled = receipt.result.clone();
            let dispose = receipt.dispose.clone();
            Ok(ChildHandle {
                child_id: receipt.child_id.clone(),
                result: Arc::new(move || {
                    let settled = settled.clone();
                    Box::pin(async move {
                        let result = settled.wait().await.map_err(|failure| failure.message())?;
                        let mut out = json!({"output": result.output, "stopReason": result.stop_reason.as_str()});
                        if let Some(structured) = result.structured {
                            out["structured"] = structured;
                        }
                        Ok(out)
                    })
                }),
                dispose: Arc::new(move || {
                    let dispose = dispose.clone();
                    Box::pin(async move { dispose().await.map_err(|failure| failure.message()) })
                }),
            })
        })
    }
}

struct Child {
    receipt: ChildHandle,
    disposal: Option<Latch<()>>,
}

#[derive(Default)]
struct RunState {
    children: BTreeMap<u64, Child>,
    pending: usize,
    live_agents: BTreeMap<u64, WorkflowAgentInfo>,
    started: u64,
    terminal: bool,
    cancel_reason: Option<String>,
}

/// `PtcWorkflowRun`.
pub struct PtcWorkflowRun {
    me: Weak<PtcWorkflowRun>,
    ctx: Context,
    info: WorkflowRunInfo,
    runtime: PtcRuntimeHandle,
    subagents: Option<Arc<dyn Children>>,
    parent: AgentRef,
    init: Value,
    provider: String,
    policy: SandboxExecutionPolicy,
    controller: AbortController,
    aborted: watch::Sender<bool>,
    pending_idle: watch::Sender<usize>,
    state: Mutex<RunState>,
    cwd: Latch<Result<String, String>>,
    result: Latch<WorkflowResult>,
}

fn object(value: &Value) -> Result<&Map<String, Value>, String> {
    value.as_object().ok_or_else(|| "workflow binding requires an object".to_owned())
}

fn text(value: Option<&Value>, name: &str) -> Result<String, String> {
    value.and_then(Value::as_str).map(str::to_owned).ok_or_else(|| format!("workflow {name} must be a string"))
}

fn optional_text(record: &Map<String, Value>, key: &str, name: &str) -> Result<Option<String>, String> {
    match record.get(key) {
        None => Ok(None),
        Some(value) => text(Some(value), name).map(Some),
    }
}

fn safe_integer(value: Option<&Value>) -> Option<i64> {
    let n = value?.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0).then_some(n as i64)
}

/// `agentInfo(value)`.
fn agent_info(value: &Value) -> Result<WorkflowAgentInfo, String> {
    let info = object(value)?;
    let seq = safe_integer(info.get("seq")).filter(|seq| *seq >= 1).ok_or("workflow agent sequence must be a positive integer")?;
    Ok(WorkflowAgentInfo {
        seq: seq as u64,
        label: text(info.get("label"), "agent label")?,
        child_id: text(info.get("childId"), "child id")?,
        phase: optional_text(info, "phase", "agent phase")?,
        outcome: None,
    })
}

enum Progress {
    Phase(String),
    Log(String),
    AgentStart(WorkflowAgentInfo),
    AgentEnd(WorkflowAgentInfo),
}

fn progress(value: &Value) -> Result<Progress, String> {
    let event = object(value)?;
    match event.get("type").and_then(Value::as_str) {
        Some("phase") => Ok(Progress::Phase(text(event.get("title"), "phase")?)),
        Some("log") => Ok(Progress::Log(text(event.get("message"), "log")?)),
        Some("agent-start") => Ok(Progress::AgentStart(agent_info(event.get("info").unwrap_or(&Value::Null))?)),
        Some("agent-end") => {
            let info = event.get("info").unwrap_or(&Value::Null);
            let outcome = object(info)?.get("outcome").and_then(Value::as_str).unwrap_or_default().to_owned();
            if !["completed", "failed", "cancelled"].contains(&outcome.as_str()) {
                return Err("invalid workflow agent outcome".into());
            }
            Ok(Progress::AgentEnd(WorkflowAgentInfo { outcome: Some(outcome), ..agent_info(info)? }))
        }
        _ => Err("invalid workflow progress event".into()),
    }
}

/// `workflowResult(value)`.
fn workflow_result(value: &Value) -> Result<WorkflowResult, String> {
    let result = object(value)?;
    let stop_reason = match result.get("stopReason").and_then(Value::as_str) {
        Some("completed") => StopReason::Completed,
        Some("error") => StopReason::Error,
        Some("cancelled") => StopReason::Cancelled,
        _ => return Err("invalid workflow stop reason".into()),
    };
    let agents_started = safe_integer(result.get("agentsStarted")).filter(|n| *n >= 0).ok_or("invalid workflow agent count")?;
    let Some(value) = result.get("value") else { return Err("workflow result is missing its value".into()) };
    Ok(WorkflowResult {
        value: value.clone(),
        stop_reason,
        agents_started: agents_started as u64,
        error: optional_text(result, "error", "error")?,
        error_code: match result.get("errorCode") {
            None => None,
            Some(code) => Some(code.as_str().and_then(WorkflowErrorCode::parse).ok_or("invalid workflow error code")?),
        },
    })
}

impl PtcWorkflowRun {
    fn this(&self) -> Option<Arc<PtcWorkflowRun>> {
        self.me.upgrade()
    }

    fn abort(&self, reason: &str) {
        self.controller.abort(AbortReason::Other(reason.to_owned()));
        let _ = self.aborted.send(true);
    }

    /// `requireActive()`: throws the abort reason once cancelled or settled.
    fn require_active(&self) -> Result<(), String> {
        match self.controller.signal().reason() {
            Some(reason) => Err(reason.display()),
            None => Ok(()),
        }
    }

    fn emit_phase(&self, title: &str) {
        emit_contained(&self.ctx, "workflow/phase", self.ctx.listeners::<WorkflowPhaseEvent>(), |l| l(&self.info, title));
    }

    fn emit_log(&self, message: &str) {
        emit_contained(&self.ctx, "workflow/log", self.ctx.listeners::<WorkflowLogEvent>(), |l| l(&self.info, message));
    }

    fn end_agent(&self, info: WorkflowAgentInfo) {
        if self.state.lock().unwrap().live_agents.remove(&info.seq).is_none() {
            return;
        }
        emit_contained(&self.ctx, "workflow/agent-end", self.ctx.listeners::<WorkflowAgentEndEvent>(), |l| l(&self.info, &info));
    }

    fn on_progress(&self, event: Progress) -> Result<(), String> {
        self.require_active()?;
        match event {
            Progress::Phase(title) => self.emit_phase(&title),
            Progress::Log(message) => self.emit_log(&message),
            Progress::AgentStart(info) => {
                self.state.lock().unwrap().live_agents.insert(info.seq, info.clone());
                emit_contained(&self.ctx, "workflow/agent-start", self.ctx.listeners::<WorkflowAgentStartEvent>(), |l| l(&self.info, &info));
            }
            Progress::AgentEnd(info) => self.end_agent(info),
        }
        Ok(())
    }

    fn track(&self, delta: isize) {
        let mut state = self.state.lock().unwrap();
        state.pending = (state.pending as isize + delta) as usize;
        let _ = self.pending_idle.send(state.pending);
    }

    fn signal(&self) -> crate::plugin_host::registries::Signal {
        self.aborted.subscribe()
    }

    async fn start_child(self: Arc<Self>, value: Value) -> Result<Value, String> {
        let request = object(&value)?;
        let prompt = text(request.get("prompt"), "prompt")?;
        let provider = optional_text(request, "provider", "provider")?;
        let model = optional_text(request, "model", "model")?;
        let schema = match request.get("schema") {
            None => None,
            Some(candidate) => {
                object(candidate)?;
                crate::plugins::subagent::json_schema::assert_object_json_schema(candidate)?;
                Some(candidate.clone())
            }
        };
        self.require_active()?;
        let call_id = {
            let mut state = self.state.lock().unwrap();
            state.started += 1;
            state.started
        };
        let cwd = self.cwd.wait().await?;
        let subagents = self.subagents.clone().ok_or_else(|| "the subagents service is unavailable".to_owned())?;
        let receipt = subagents
            .start(ChildStart {
                provider: self.provider.clone(),
                label: format!("{} child {call_id}", self.info.meta["name"].as_str().unwrap_or_default()),
                signal: self.signal(),
                cwd,
                prompt,
                parent: self.parent.clone(),
                agent_provider: provider,
                agent_model: model,
                output_schema: schema,
            })
            .await?;
        let child_id = receipt.child_id.clone();
        self.state.lock().unwrap().children.insert(call_id, Child { receipt, disposal: None });
        if self.controller.signal().aborted() {
            self.clone().dispose_child(call_id).await;
            return Err("workflow child started after cancellation".into());
        }
        Ok(json!({"callId": call_id, "childId": child_id}))
    }

    fn child(&self, value: &Value) -> Result<ChildHandle, (u64, String)> {
        self.require_active().map_err(|e| (0, e))?;
        let call_id = safe_integer(object(value).map_err(|e| (0, e))?.get("callId"))
            .ok_or((0, "workflow child call id must be an integer".to_owned()))?;
        let state = self.state.lock().unwrap();
        state
            .children
            .get(&(call_id as u64))
            .map(|child| child.receipt.clone())
            .ok_or((0, "workflow child call is not active".to_owned()))
    }

    async fn child_result(self: Arc<Self>, receipt: ChildHandle) -> Result<Value, String> {
        let signal = self.controller.signal();
        if let Some(reason) = signal.reason() {
            return Err(reason.display());
        }
        tokio::select! {
            settled = (receipt.result)() => settled,
            reason = signal.wait() => Err(reason.display()),
        }
    }

    fn dispose_child(self: Arc<Self>, call_id: u64) -> BoxFuture<'static, ()> {
        let latch = {
            let mut state = self.state.lock().unwrap();
            let Some(child) = state.children.get_mut(&call_id) else { return Box::pin(async {}) };
            if let Some(latch) = &child.disposal {
                let latch = latch.clone();
                return Box::pin(async move { latch.wait().await });
            }
            let latch = Latch::new();
            child.disposal = Some(latch.clone());
            let dispose = child.receipt.dispose.clone();
            let run = self.clone();
            let settle = latch.clone();
            tokio::spawn(async move {
                if let Err(failure) = dispose().await {
                    run.ctx.warn(format!("workflow-ptc: child dispose failed: Error: {failure}"));
                }
                run.state.lock().unwrap().children.remove(&call_id);
                settle.set(());
            });
            latch
        };
        Box::pin(async move { latch.wait().await })
    }

    fn bindings(self: &Arc<Self>) -> PtcBindingNamespace {
        let weak = Arc::downgrade(self);
        let with = move |f: fn(Arc<PtcWorkflowRun>, Value) -> BoxFuture<'static, Result<Value, String>>| -> PtcBindingFunction {
            let weak = weak.clone();
            Arc::new(move |value: Value| {
                let run = weak.upgrade();
                Box::pin(async move {
                    let run = run.ok_or_else(|| "workflow run ended".to_owned())?;
                    f(run, value).await.map(PtcResolution::json)
                })
            })
        };
        let functions: Vec<(String, PtcBindingFunction)> = vec![
            ("begin".into(), with(|run, _| Box::pin(async move { run.require_active().map(|_| run.init.clone()) }))),
            (
                "startChild".into(),
                with(|run, value| {
                    Box::pin(async move {
                        run.track(1);
                        let outcome = run.clone().start_child(value).await;
                        run.track(-1);
                        outcome
                    })
                }),
            ),
            (
                "childResult".into(),
                with(|run, value| {
                    Box::pin(async move {
                        let receipt = run.child(&value).map_err(|(_, e)| e)?;
                        run.track(1);
                        let outcome = run.clone().child_result(receipt).await;
                        run.track(-1);
                        outcome
                    })
                }),
            ),
            (
                "disposeChild".into(),
                with(|run, value| {
                    Box::pin(async move {
                        run.require_active()?;
                        let call_id = safe_integer(object(&value)?.get("callId")).ok_or("workflow child call id must be an integer")?;
                        if !run.state.lock().unwrap().children.contains_key(&(call_id as u64)) {
                            return Err("workflow child call is not active".into());
                        }
                        run.clone().dispose_child(call_id as u64).await;
                        Ok(Value::Null)
                    })
                }),
            ),
            (
                "progress".into(),
                with(|run, value| {
                    Box::pin(async move {
                        let batch = value.as_array().ok_or("workflow progress requires an array of events")?;
                        let events = batch.iter().map(progress).collect::<Result<Vec<_>, _>>()?;
                        for event in events {
                            run.on_progress(event)?;
                        }
                        Ok(Value::Null)
                    })
                }),
            ),
        ];
        PtcBindingNamespace { global: "workflowHost".into(), functions, error_class: None }
    }

    fn cancelled(&self) -> WorkflowResult {
        let state = self.state.lock().unwrap();
        WorkflowResult {
            value: Value::Null,
            stop_reason: StopReason::Cancelled,
            error: Some(format!("workflow run cancelled: {}", state.cancel_reason.clone().unwrap_or_default())),
            error_code: None,
            agents_started: state.started,
        }
    }

    fn failed(&self, error: String) -> WorkflowResult {
        WorkflowResult {
            value: Value::Null,
            stop_reason: StopReason::Error,
            error: Some(error),
            error_code: None,
            agents_started: self.state.lock().unwrap().started,
        }
    }

    async fn execute(self: &Arc<Self>) -> Result<WorkflowResult, String> {
        let cwd = self.cwd.wait().await?;
        self.require_active()?;
        let sandbox_mode = self.runtime.sandbox_mode();
        if sandbox_mode.is_none() && self.policy.mode != SandboxMode::DangerFullAccess {
            return Err(format!("Error: workflow runtime cannot enforce the {} file policy", self.policy.mode.as_str()));
        }
        let request = PtcRunRequest {
            program: program_for(self.runtime.program_format()),
            bindings: vec![self.bindings()],
            cwd: Some(cwd),
            sandbox_policy: sandbox_mode.map(|_| self.policy.clone()),
            timeout_ms: Some(None),
            signal: Some(self.controller.signal()),
            ..PtcRunRequest::default()
        };
        let spec = self.runtime.resolve(request).map_err(|error| error.display())?;
        let outcome = self.runtime.run(spec).await.map_err(|error| error.display())?;
        self.state.lock().unwrap().terminal = true;
        if self.state.lock().unwrap().cancel_reason.is_some() {
            return Ok(self.cancelled());
        }
        if let Some(error) = outcome.error {
            return Ok(self.failed(format!("workflow execution failed ({}): {}", error.kind.as_str(), error.message)));
        }
        workflow_result(outcome.value.as_ref().unwrap_or(&Value::Null)).map_err(|message| format!("Error: {message}"))
    }

    /// `drive()`: the result never fails; children and progress quiesce first.
    async fn drive(self: Arc<Self>) -> WorkflowResult {
        let outcome = self.execute().await;
        let result = {
            self.state.lock().unwrap().terminal = true;
            let cancelled = self.state.lock().unwrap().cancel_reason.is_some();
            match outcome {
                Ok(result) => result,
                Err(_) if cancelled => self.cancelled(),
                Err(error) => self.failed(error),
            }
        };
        self.abort("workflow settled");
        let ids: Vec<u64> = self.state.lock().unwrap().children.keys().copied().collect();
        for id in &ids {
            tokio::spawn(self.clone().dispose_child(*id));
        }
        let mut pending = self.pending_idle.subscribe();
        let _ = pending.wait_for(|count| *count == 0).await;
        let ids: Vec<u64> = self.state.lock().unwrap().children.keys().copied().collect();
        for id in ids {
            self.clone().dispose_child(id).await;
        }
        self.state.lock().unwrap().children.clear();
        let live: Vec<WorkflowAgentInfo> = self.state.lock().unwrap().live_agents.values().cloned().collect();
        for info in live {
            self.end_agent(WorkflowAgentInfo { outcome: Some("cancelled".into()), ..info });
        }
        result
    }
}

impl WorkflowRun for PtcWorkflowRun {
    fn id(&self) -> String {
        self.info.id.clone()
    }
    fn meta(&self) -> Value {
        self.info.meta.clone()
    }
    fn result(&self) -> BoxFuture<'static, WorkflowResult> {
        let latch = self.result.clone();
        Box::pin(async move { latch.wait().await })
    }
    fn cancel(&self, reason: Option<String>) {
        let reason = reason.unwrap_or_else(|| "workflow cancelled".into());
        {
            let mut state = self.state.lock().unwrap();
            if state.terminal || state.cancel_reason.is_some() {
                return;
            }
            state.cancel_reason = Some(reason.clone());
        }
        self.abort(&reason);
        let ids: Vec<u64> = self.state.lock().unwrap().children.keys().copied().collect();
        if let Some(run) = self.this() {
            for id in ids {
                tokio::spawn(run.clone().dispose_child(id));
            }
        }
    }
    fn dispose(&self) -> BoxFuture<'static, ()> {
        self.cancel(Some("workflow disposed".into()));
        let latch = self.result.clone();
        Box::pin(async move {
            latch.wait().await;
        })
    }
}

/// `PtcWorkflowEngine`.
pub struct PtcWorkflowEngine {
    ctx: Context,
    config: Config,
}

fn resolve_max_total_agents(requested: Option<f64>, ceiling: u64) -> Result<u64, WorkflowError> {
    let Some(requested) = requested else { return Ok(ceiling) };
    if requested.fract() != 0.0 || requested.abs() > 9_007_199_254_740_991.0 || requested < 1.0 {
        return Err(WorkflowError::new("workflow maxTotalAgents must be a positive safe integer", WorkflowErrorCode::InvalidArgument));
    }
    if requested as u64 > ceiling {
        return Err(WorkflowError::new(
            format!("workflow maxTotalAgents {} exceeds the engine ceiling {ceiling}", requested as u64),
            WorkflowErrorCode::InvalidArgument,
        ));
    }
    Ok(requested as u64)
}

impl PtcWorkflowEngine {
    pub(crate) async fn start_run(
        ctx: Context,
        host: Arc<dyn EngineHost>,
        config: Config,
        request: WorkflowStartRequest,
    ) -> Result<Arc<dyn WorkflowRun>, StartError> {
        let meta = validate_meta(&request.meta).map_err(StartError::Workflow)?;
        let name = meta["name"].as_str().unwrap_or_default().to_owned();
        assert_body_parses(&request.script, &name).await?;
        let Some(subagents) = host.children() else {
            return Err(StartError::Other { name: "Error".into(), message: "the subagents service is unavailable".into() });
        };
        let provider = request.subagent_provider.clone().unwrap_or_else(|| config.provider.clone());
        if provider.is_empty() || provider != provider.trim() {
            return Err(StartError::Workflow(WorkflowError::new(
                "workflow subagentProvider must be a non-empty normalized string",
                WorkflowErrorCode::InvalidArgument,
            )));
        }
        if !subagents.has_provider(&provider) {
            return Err(StartError::Workflow(WorkflowError::new(
                format!("no subagent provider registered for \"{provider}\""),
                WorkflowErrorCode::AgentStart,
            )));
        }
        let max_total_agents = resolve_max_total_agents(request.max_total_agents, config.max_total_agents).map_err(StartError::Workflow)?;
        let runtime = host.runtime().ok_or_else(|| StartError::Other { name: "Error".into(), message: "the ptcRuntime service is unavailable".into() })?;
        let max_concurrent = if config.max_concurrent_agents == 0 {
            let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as i64;
            16.min(1.max(cores - 2)) as u64
        } else {
            config.max_concurrent_agents
        };
        let mut init = Map::new();
        init.insert("meta".into(), meta.clone());
        init.insert("body".into(), request.script.clone().into());
        if let Some(args) = &request.args {
            init.insert("args".into(), args.clone());
        }
        init.insert(
            "limits".into(),
            json!({
                "maxConcurrentAgents": max_concurrent,
                "maxTotalAgents": max_total_agents,
                "maxItemsPerCall": config.max_items_per_call,
                "syncTimeoutMs": config.sync_timeout_ms,
            }),
        );
        let policy = host.policy(&request.parent)?;
        let info = WorkflowRunInfo { id: crate::plugins::new_id(), meta };
        let run = launch(Launch {
            ctx: ctx.clone(),
            host: host.clone(),
            runtime,
            subagents: Some(subagents),
            parent: request.parent.clone(),
            info,
            init: Value::Object(init),
            provider,
            policy,
            signal: request.signal.clone(),
        });
        Ok(run)
    }
}


/// The inputs of one run (`new PtcWorkflowRun(...)`).
pub(crate) struct Launch {
    pub ctx: Context,
    pub host: Arc<dyn EngineHost>,
    pub runtime: PtcRuntimeHandle,
    pub subagents: Option<Arc<dyn Children>>,
    pub parent: AgentRef,
    pub info: WorkflowRunInfo,
    pub init: Value,
    pub provider: String,
    pub policy: SandboxExecutionPolicy,
    pub signal: Option<AbortSignal>,
}

/// Create the run, emit `workflow/start` and begin driving it.
pub(crate) fn launch(launch: Launch) -> Arc<PtcWorkflowRun> {
    let Launch { ctx, host, runtime, subagents, parent, info, init, provider, policy, signal } = launch;
        let run = Arc::new_cyclic(|me| PtcWorkflowRun {
        me: me.clone(),
        ctx: ctx.clone(),
        info: info.clone(),
        runtime,
        subagents,
        parent: parent.clone(),
        init,
        provider,
        policy,
        controller: AbortController::new(),
        aborted: watch::channel(false).0,
        pending_idle: watch::channel(0).0,
        state: Mutex::default(),
        cwd: Latch::new(),
        result: Latch::new(),
    });
    if let Some(signal) = signal.clone() {
        if signal.aborted() {
            run.cancel(Some("workflow signal aborted".into()));
        } else {
            let weak = Arc::downgrade(&run);
            let settled = run.result.clone();
            tokio::spawn(async move {
                tokio::select! {
                    _ = signal.wait() => {
                        if let Some(run) = weak.upgrade() {
                            run.cancel(Some("workflow signal aborted".into()));
                        }
                    }
                    _ = settled.wait() => {}
                }
            });
        }
    }
    {
        let run = run.clone();
        let ensure = host.ensure_cwd(&parent, run.signal());
        tokio::spawn(async move {
            run.cwd.set(ensure.await);
        });
    }
    emit_contained(&ctx, "workflow/start", ctx.listeners::<WorkflowStartEvent>(), |l| l(&info));
    {
        let run = run.clone();
        tokio::spawn(async move {
            let result = run.clone().drive().await;
            run.result.set(result.clone());
            emit_contained(&run.ctx, "workflow/end", run.ctx.listeners::<WorkflowEndEvent>(), |l| l(&run.info, &result));
        });
    }
    run
}

impl WorkflowEngine for PtcWorkflowEngine {
    fn start(&self, request: WorkflowStartRequest) -> BoxFuture<'static, Result<Arc<dyn WorkflowRun>, StartError>> {
        let host: Arc<dyn EngineHost> = Arc::new(ContextHost(self.ctx.clone()));
        Box::pin(Self::start_run(self.ctx.clone(), host, self.config.clone(), request))
    }
}

/// The `@deepseek-ai/dsh-workflow-ptc` plugin.
pub struct WorkflowPtcPlugin;

impl Plugin for WorkflowPtcPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-workflow-ptc"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subagents", "ptcRuntime", "sandboxPolicy", "workingDirectory"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = Config::parse(&config)?;
        let runtime = ptc_runtime(ctx).ok_or("the ptcRuntime service is unavailable")?;
        if runtime.language() != "typescript" {
            return Err("workflow-ptc requires the Node TypeScript PTC runtime".into());
        }
        let engine: WorkflowEngineHandle = Arc::new(PtcWorkflowEngine { ctx: ctx.clone(), config });
        ctx.provide("workflowEngine", Arc::new(engine), None)?;
        Ok(())
    }
}

/// Keep `AbortSignal` in scope for callers building requests.
pub type Signal = AbortSignal;
