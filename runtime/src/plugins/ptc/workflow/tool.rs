//! `@deepseek-ai/dsh-tool-workflow` (packages/workflow/tool-workflow): the
//! model-facing `workflow` tool over `ctx.workflowEngine` (`index.ts`), its
//! durable run records in the parent Session (`tool-workflow/*`) and the
//! live-progress mirror into background jobs (`record.ts`).
//!
//! The advertised schema and description are the original's projected
//! definition (`resources/sdk-cli-catalog.json` `tools.workflow`, captured
//! from the original's requests), renamed for `toolName` and without
//! `run_in_background` when it is disabled.
use super::{
    workflow_engine, StartError, StopReason, WorkflowAgentEndEvent, WorkflowAgentInfo, WorkflowAgentStartEvent, WorkflowLogEvent,
    WorkflowPhaseEvent, WorkflowResult, WorkflowRun, WorkflowRunInfo, WorkflowStartRequest,
};
use crate::job_output_ring::{AppendOptions, Channel};
use crate::local_jobs::{Hooks, JobRequest, Outcome, TerminalStatus, ToolCall};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{PromptSection, SectionLifecycle, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, ToolScope, Tools};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::shell::jobs::{text as wire_text, wire, JobsService};
use crate::plugins::shell::signal::{AbortController, AbortReason};
use crate::plugins::shell::tool_support::ToolError;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Resolved config.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub tool_name: String,
    pub max_result_chars: usize,
    pub enable_run_in_background: bool,
}

impl Config {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let tool_name = match config.get("toolName") {
            None | Some(Value::Null) => "workflow".to_owned(),
            Some(Value::String(name)) => name.clone(),
            Some(other) => return Err(format!("expected string but got {other}")),
        };
        let max_result_chars = match config.get("maxResultChars") {
            None | Some(Value::Null) => 50_000,
            Some(value) => match value.as_f64() {
                Some(n) if n.fract() == 0.0 && n >= 1.0 => n as usize,
                _ => return Err(format!("expected integer >= 1 but got {value}")),
            },
        };
        let enable_run_in_background = match config.get("enableRunInBackground") {
            None | Some(Value::Null) => true,
            Some(Value::Bool(b)) => *b,
            Some(other) => return Err(format!("expected boolean but got {other}")),
        };
        Ok(Self { tool_name, max_result_chars, enable_run_in_background })
    }
}

/// The tool definition for `config` (from the original's projected schema).
pub fn definition(config: &Config) -> ToolDefinition {
    let captured = crate::plugins::captured::tool("workflow").expect("captured workflow schema");
    let mut parameters = captured.parameters;
    if !config.enable_run_in_background {
        if let Some(properties) = parameters["properties"].as_object_mut() {
            properties.remove("run_in_background");
        }
    }
    ToolDefinition { name: config.tool_name.clone(), description: captured.description, parameters, defer_loading: false }
}

/// `JSON.stringify(value, null, 2)` with ECMAScript number text.
pub fn pretty_json(value: &Value) -> String {
    fn write(out: &mut String, value: &Value, indent: usize) {
        let pad = |n: usize| "  ".repeat(n);
        match value {
            Value::Number(n) => out.push_str(&match (n.as_i64(), n.as_u64()) {
                (Some(i), _) => i.to_string(),
                (None, Some(u)) => u.to_string(),
                _ => crate::scalar_ops::number_text(n.as_f64().unwrap_or(f64::NAN)),
            }),
            Value::Array(items) if items.is_empty() => out.push_str("[]"),
            Value::Array(items) => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&pad(indent + 1));
                    write(out, item, indent + 1);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(indent));
                out.push(']');
            }
            Value::Object(map) if map.is_empty() => out.push_str("{}"),
            Value::Object(map) => {
                out.push_str("{\n");
                for (i, (key, item)) in map.iter().enumerate() {
                    out.push_str(&pad(indent + 1));
                    out.push_str(&serde_json::to_string(key).expect("key"));
                    out.push_str(": ");
                    write(out, item, indent + 1);
                    out.push_str(if i + 1 < map.len() { ",\n" } else { "\n" });
                }
                out.push_str(&pad(indent));
                out.push('}');
            }
            other => out.push_str(&serde_json::to_string(other).expect("scalar")),
        }
    }
    let mut out = String::new();
    write(&mut out, value, 0);
    out
}

/// `renderResult(name, agentsStarted, value, maxChars)`; lengths count UTF-16 units.
pub fn render_result(name: &str, agents_started: u64, value: &Value, max_chars: usize) -> String {
    let rendered = pretty_json(value);
    let units = rendered.encode_utf16().count();
    let clipped = if units > max_chars {
        let mut taken = 0usize;
        let mut end = 0usize;
        for c in rendered.chars() {
            let width = c.len_utf16();
            if taken + width > max_chars {
                break;
            }
            taken += width;
            end += c.len_utf8();
        }
        format!("{}\n… [truncated: {} more characters]", &rendered[..end], units - max_chars)
    } else {
        rendered
    };
    let plural = if agents_started == 1 { "" } else { "s" };
    format!("workflow \"{name}\" completed ({agents_started} agent{plural}).\nReturn value:\n{clipped}")
}

fn workflow_error(name: &'static str, code: &str, message: String) -> ToolError {
    ToolError::harness(name, code, message)
}

/// `stopReasonError(result)`.
fn stop_reason_error(result: &WorkflowResult) -> Option<ToolError> {
    match result.stop_reason {
        StopReason::Completed => None,
        StopReason::Cancelled => Some(workflow_error(
            "WorkflowError",
            "CANCELLED",
            format!("workflow run was cancelled{}", result.error.as_ref().map(|e| format!(" ({e})")).unwrap_or_default()),
        )),
        StopReason::Error => Some(workflow_error(
            "WorkflowError",
            result.error_code.map_or("RUN_FAILED", |code| code.as_str()),
            format!("workflow run failed: {}", result.error.clone().unwrap_or_else(|| "unknown error".into())),
        )),
    }
}

fn start_error(error: StartError) -> ToolError {
    match error {
        StartError::Workflow(error) => ToolError::harness("WorkflowError", error.code.as_str(), error.message),
        StartError::Other { message, .. } => ToolError::plain(message),
    }
}

/// Durable top-level run records in the parent Session (`createWorkflowRecorder`).
#[derive(Default)]
struct Recorder {
    active: Mutex<HashMap<String, AgentRef>>,
}

impl Recorder {
    fn append(&self, ctx: &Context, session: &AgentRef, kind: &str, data: Value) -> bool {
        match session.append(kind, data, None, false) {
            Ok(_) => true,
            Err(error) => {
                ctx.warn(format!("tool-workflow: disabled durable record after {kind} append failed: Error: {error}"));
                false
            }
        }
    }
    fn start(&self, ctx: &Context, session: &AgentRef, run: &dyn WorkflowRun) {
        let data = json!({"runId": run.id(), "name": run.meta()["name"]});
        if self.append(ctx, session, "tool-workflow/run-start", data) {
            self.active.lock().unwrap().insert(run.id(), session.clone());
        }
    }
    fn finish(&self, ctx: &Context, run_id: &str, stop_reason: StopReason) {
        let session = self.active.lock().unwrap().remove(run_id);
        if let Some(session) = session {
            self.append(ctx, &session, "tool-workflow/run-end", json!({"runId": run_id, "stopReason": stop_reason.as_str()}));
        }
    }
    fn abandon(&self, run_id: &str) {
        self.active.lock().unwrap().remove(run_id);
    }
    fn member(&self, ctx: &Context, info: &WorkflowRunInfo, kind: &str, data: Value) {
        let session = self.active.lock().unwrap().get(&info.id).cloned();
        if let Some(session) = session {
            if !self.append(ctx, &session, kind, data) {
                self.active.lock().unwrap().remove(&info.id);
            }
        }
    }
}

/// Job-ring taps for background runs (`createWorkflowRecordMirror`).
#[derive(Default)]
struct Mirror {
    active: Mutex<HashMap<String, crate::local_jobs::Producer>>,
}

impl Mirror {
    fn with(&self, run_id: &str, f: impl FnOnce(&crate::local_jobs::Producer)) {
        if let Some(job) = self.active.lock().unwrap().get(run_id) {
            f(job);
        }
    }
}

fn log(job: &crate::local_jobs::Producer, text: String) {
    job.append(wire(&text), AppendOptions { channel: Some(Channel::Log), gap_before: None });
}

struct WorkflowTool {
    ctx: Context,
    config: Config,
    definition: ToolDefinition,
    recorder: Arc<Recorder>,
    mirror: Arc<Mirror>,
}

impl WorkflowTool {
    /// `root` is `exec.rootCallId`: the model-requested call owning a nested
    /// (program) call, or the call itself.
    async fn execute(self: Arc<Self>, call: ToolInvocation, root: String) -> Result<ToolOutcome, ToolError> {
        let args = call.arguments.clone();
        let violations = crate::plugins::agentflow::validate_args(&self.definition.parameters, &args);
        if !violations.is_empty() {
            return Err(ToolError::args(&violations));
        }
        let engine = workflow_engine(&self.ctx).ok_or_else(|| ToolError::plain("the workflowEngine service is unavailable"))?;
        let name = args["meta"]["name"].as_str().unwrap_or_default().to_owned();
        let request = |signal| WorkflowStartRequest {
            script: args["script"].as_str().unwrap_or_default().to_owned(),
            meta: args["meta"].clone(),
            args: args.get("args").cloned(),
            subagent_provider: None,
            max_total_agents: None,
            parent: call.agent.clone(),
            signal,
        };
        if args.get("run_in_background") == Some(&Value::Bool(true)) {
            if !self.config.enable_run_in_background {
                return Err(ToolError::args(&["run_in_background is disabled for this tool".into()]));
            }
            return self.start_background(&call, &root, request(None), &name).await;
        }
        // Bridge the step's signal into the engine's cancellation.
        let controller = AbortController::new();
        let mut step = call.signal.clone();
        let bridge = {
            let controller = controller.clone();
            tokio::spawn(async move {
                if step.wait_for(|aborted| *aborted).await.is_ok() {
                    controller.abort(AbortReason::Other("AbortError: This operation was aborted".into()));
                }
            })
        };
        let started = engine.start(request(Some(controller.signal()))).await;
        let run = match started {
            Ok(run) => run,
            Err(error) => {
                bridge.abort();
                return Err(start_error(error));
            }
        };
        let records_run = true;
        if records_run {
            self.recorder.start(&self.ctx, &call.agent, &*run);
        }
        let result = run.result().await;
        bridge.abort();
        run.dispose().await;
        if records_run {
            self.recorder.finish(&self.ctx, &run.id(), result.stop_reason);
            self.recorder.abandon(&run.id());
        }
        if let Some(error) = stop_reason_error(&result) {
            if *call.signal.borrow() {
                return Err(ToolError::aborted());
            }
            return Err(error);
        }
        let value = json!({"kind": "foreground", "runId": run.id(), "agentsStarted": result.agents_started, "result": result.value});
        let text = render_result(&name, result.agents_started, &result.value, self.config.max_result_chars);
        Ok(ToolOutcome::success(vec![json!({"type": "text", "text": text})], value))
    }

    async fn start_background(&self, call: &ToolInvocation, root: &str, request: WorkflowStartRequest, name: &str) -> Result<ToolOutcome, ToolError> {
        let Some(jobs) = self.ctx.get::<JobsService>("jobs") else {
            return Err(ToolError::harness(
                "ToolContextUnavailableError",
                "TOOL_CONTEXT_UNAVAILABLE",
                "background jobs unavailable: load @deepseek-ai/dsh-jobs and @deepseek-ai/dsh-tool-jobs",
            ));
        };
        let engine = workflow_engine(&self.ctx).ok_or_else(|| ToolError::plain("the workflowEngine service is unavailable"))?;
        // Known difference: the engine validates (asynchronously) before the
        // job is registered; a rejection registers nothing, as in the original.
        let run = engine.start(request).await.map_err(start_error)?;
        let run_id = run.id();
        let started = jobs.start(
            JobRequest {
                kind: wire("workflow"),
                label: wire(name),
                owner: Some(wire(&call.agent.id())),
                tool_call: Some(ToolCall { call_id: wire(&call.call_id), root_call_id: wire(root) }),
                output_limit_bytes: None,
            },
            Vec::new(),
            |producer| {
                self.mirror.active.lock().unwrap().insert(run_id.clone(), producer);
                self.recorder.start(&self.ctx, &call.agent, &*run);
                let done = {
                    let run = run.clone();
                    let ctx = self.ctx.clone();
                    let mirror = self.mirror.clone();
                    let recorder = self.recorder.clone();
                    let name = name.to_owned();
                    let max = self.config.max_result_chars;
                    async move {
                        let result = run.result().await;
                        run.dispose().await;
                        mirror.active.lock().unwrap().remove(&run.id());
                        recorder.finish(&ctx, &run.id(), result.stop_reason);
                        recorder.abandon(&run.id());
                        Ok(job_outcome(&result, &name, max))
                    }
                };
                let cancel_run = run.clone();
                Ok(Hooks {
                    cancel: Arc::new(move |reason| {
                        cancel_run.cancel(Some(reason.as_ref().map(wire_text).unwrap_or_else(|| "background workflow job killed".into())));
                        Ok(())
                    }),
                    done,
                })
            },
        );
        let job_id = match started {
            Ok(id) => id,
            Err(error) => {
                self.mirror.active.lock().unwrap().remove(&run_id);
                self.recorder.abandon(&run_id);
                run.cancel(Some("background workflow job killed".into()));
                run.dispose().await;
                return Err(error);
            }
        };
        let value = json!({"kind": "background", "jobId": job_id, "runId": run_id});
        let text = format!(
            "workflow \"{name}\" started in the background as job {job_id}. Its return value arrives with the completion notice; check on it with job_output, stop it with job_kill."
        );
        Ok(ToolOutcome::success(vec![json!({"type": "text", "text": text})], value))
    }
}

/// `jobOutcomeOf(result, name, maxChars)`.
fn job_outcome(result: &WorkflowResult, name: &str, max_chars: usize) -> Outcome {
    match result.stop_reason {
        StopReason::Completed => Outcome {
            status: TerminalStatus::Completed,
            detail: Some(wire(&format!("{} agent{}", result.agents_started, if result.agents_started == 1 { "" } else { "s" }))),
            exit_code: None,
            result: Some(wire(&render_result(name, result.agents_started, &result.value, max_chars))),
        },
        StopReason::Cancelled => Outcome { status: TerminalStatus::Killed, detail: None, exit_code: None, result: None },
        StopReason::Error => Outcome {
            status: TerminalStatus::Failed,
            detail: Some(wire(result.error.as_deref().unwrap_or("unknown error"))),
            exit_code: None,
            result: None,
        },
    }
}

struct Handler(Arc<WorkflowTool>);

impl ToolHandler for Handler {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("workflow")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        let root = call.call_id.clone();
        Box::pin(async move { tool.execute(call, root).await.unwrap_or_else(|error| error.outcome()) })
    }
    fn execute_in(&self, call: ToolInvocation, scope: ToolScope) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        let root = scope.exec.root_call_id.clone();
        Box::pin(async move { tool.execute(call, root).await.unwrap_or_else(|error| error.outcome()) })
    }
}

/// The `@deepseek-ai/dsh-tool-workflow` plugin.
pub struct ToolWorkflowPlugin;

impl Plugin for ToolWorkflowPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-workflow"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "workflowEngine", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = Config::parse(&config)?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").ok_or("the systemPrompt service is unavailable")?;
        let recorder = Arc::new(Recorder::default());
        let mirror = Arc::new(Mirror::default());
        {
            let (ctx2, records) = (ctx.clone(), recorder.clone());
            ctx.on::<WorkflowAgentStartEvent>(Arc::new(move |info: &WorkflowRunInfo, agent: &WorkflowAgentInfo| {
                let mut data = json!({"runId": info.id, "seq": agent.seq, "label": agent.label});
                if let Some(phase) = &agent.phase {
                    data["phase"] = phase.clone().into();
                }
                data["childId"] = agent.child_id.clone().into();
                records.member(&ctx2, info, "tool-workflow/agent-start", data);
            }))?;
            let (ctx2, records) = (ctx.clone(), recorder.clone());
            ctx.on::<WorkflowAgentEndEvent>(Arc::new(move |info: &WorkflowRunInfo, agent: &WorkflowAgentInfo| {
                let data = json!({"runId": info.id, "seq": agent.seq, "outcome": agent.outcome});
                records.member(&ctx2, info, "tool-workflow/agent-end", data);
            }))?;
        }
        {
            let m = mirror.clone();
            ctx.on::<WorkflowPhaseEvent>(Arc::new(move |info: &WorkflowRunInfo, title: &str| {
                m.with(&info.id, |job| {
                    job.update_progress(wire(title));
                    log(job, format!("▸ {title}\n"));
                });
            }))?;
            let m = mirror.clone();
            ctx.on::<WorkflowLogEvent>(Arc::new(move |info: &WorkflowRunInfo, message: &str| {
                m.with(&info.id, |job| log(job, format!("{message}\n")));
            }))?;
            let m = mirror.clone();
            ctx.on::<WorkflowAgentStartEvent>(Arc::new(move |info: &WorkflowRunInfo, agent: &WorkflowAgentInfo| {
                m.with(&info.id, |job| log(job, format!("agent #{} {} started\n", agent.seq, agent.label)));
            }))?;
            let m = mirror.clone();
            ctx.on::<WorkflowAgentEndEvent>(Arc::new(move |info: &WorkflowRunInfo, agent: &WorkflowAgentInfo| {
                let outcome = agent.outcome.clone().unwrap_or_default();
                m.with(&info.id, |job| log(job, format!("agent #{} {outcome}\n", agent.seq)));
            }))?;
        }
        let name = config.tool_name.clone();
        prompt.section_with(
            ctx,
            PromptSection {
                name: format!("tool:{name}"),
                order: crate::plugins::captured::CATALOG["guidance"]["tool:workflow"]["order"].as_f64().unwrap_or(2600.0),
                text: Text::Static(format!(
                    "Use the {name} tool ONLY when the user explicitly asks for a workflow or for large multi-agent orchestration: you write a JavaScript script (the tool description documents the exact format) that fans work out across many subagents with phases and structured results. For one or two delegations, prefer plain subagent calls."
                )),
                interpolate: false,
            },
            SectionLifecycle {
                retirement: Some(format!("The {name} tool is no longer available. Its instructions no longer apply.")),
                ..SectionLifecycle::default()
            },
        )?;
        let definition = definition(&config);
        let tool = Arc::new(WorkflowTool { ctx: ctx.clone(), config, definition: definition.clone(), recorder, mirror });
        tools.register(ctx, definition, Some(Arc::new(Handler(tool))))?;
        Ok(())
    }
}
