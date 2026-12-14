//! `@deepseek-ai/dsh-workflow` (packages/workflow/workflow): the workflow
//! capability seam `ctx.workflowEngine`, its run vocabulary and the
//! observe-only `workflow/*` events. The package has no `apply`; an engine
//! (`dsh-workflow-ptc`) provides `workflowEngine` as a
//! [`WorkflowEngineHandle`].
pub mod engine;
pub mod tool;

use crate::plugin_host::events::Event;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::shell::signal::AbortSignal;
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// `WorkflowErrorCode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkflowErrorCode {
    ScriptParse,
    MetaInvalid,
    InvalidArgument,
    UnsupportedOption,
    UnsupportedSchema,
    AgentCap,
    ItemCap,
    AgentStart,
    AgentResult,
    ResultUnserializable,
    Cancelled,
    RunFailed,
}

impl WorkflowErrorCode {
    pub const ALL: [WorkflowErrorCode; 12] = [
        Self::ScriptParse,
        Self::MetaInvalid,
        Self::InvalidArgument,
        Self::UnsupportedOption,
        Self::UnsupportedSchema,
        Self::AgentCap,
        Self::ItemCap,
        Self::AgentStart,
        Self::AgentResult,
        Self::ResultUnserializable,
        Self::Cancelled,
        Self::RunFailed,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScriptParse => "SCRIPT_PARSE",
            Self::MetaInvalid => "META_INVALID",
            Self::InvalidArgument => "INVALID_ARGUMENT",
            Self::UnsupportedOption => "UNSUPPORTED_OPTION",
            Self::UnsupportedSchema => "UNSUPPORTED_SCHEMA",
            Self::AgentCap => "AGENT_CAP",
            Self::ItemCap => "ITEM_CAP",
            Self::AgentStart => "AGENT_START",
            Self::AgentResult => "AGENT_RESULT",
            Self::ResultUnserializable => "RESULT_UNSERIALIZABLE",
            Self::Cancelled => "CANCELLED",
            Self::RunFailed => "RUN_FAILED",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|code| code.as_str() == text)
    }
}

/// `WorkflowError` (every code is fatal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowError {
    pub code: WorkflowErrorCode,
    pub message: String,
}

impl WorkflowError {
    pub fn new(message: impl Into<String>, code: WorkflowErrorCode) -> Self {
        Self { code, message: message.into() }
    }
}

/// Why `workflowEngine.start` threw: a coded `WorkflowError` or another error
/// rendered as `String(error)`'s message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    Workflow(WorkflowError),
    Other { name: String, message: String },
}

/// `WorkflowStopReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    Completed,
    Cancelled,
    Error,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Error => "error",
        }
    }
}

/// `WorkflowResult`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkflowResult {
    pub value: Value,
    pub stop_reason: StopReason,
    pub error: Option<String>,
    pub error_code: Option<WorkflowErrorCode>,
    pub agents_started: u64,
}

impl WorkflowResult {
    /// `WorkflowResultInfo`: the result without its value.
    pub fn info(&self) -> Value {
        let mut out = Map::new();
        out.insert("stopReason".into(), self.stop_reason.as_str().into());
        if let Some(error) = &self.error {
            out.insert("error".into(), error.clone().into());
        }
        if let Some(code) = self.error_code {
            out.insert("errorCode".into(), code.as_str().into());
        }
        out.insert("agentsStarted".into(), json!(self.agents_started));
        Value::Object(out)
    }
}

/// `WorkflowRunInfo`: id and validated meta.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkflowRunInfo {
    pub id: String,
    pub meta: Value,
}

/// `WorkflowAgentInfo` (`outcome` set for `WorkflowAgentEndInfo`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkflowAgentInfo {
    pub seq: u64,
    pub label: String,
    pub phase: Option<String>,
    pub child_id: String,
    pub outcome: Option<String>,
}

impl WorkflowAgentInfo {
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("seq".into(), json!(self.seq));
        out.insert("label".into(), self.label.clone().into());
        if let Some(phase) = &self.phase {
            out.insert("phase".into(), phase.clone().into());
        }
        out.insert("childId".into(), self.child_id.clone().into());
        if let Some(outcome) = &self.outcome {
            out.insert("outcome".into(), outcome.clone().into());
        }
        Value::Object(out)
    }
}

/// `WorkflowStartRequest`.
#[derive(Clone)]
pub struct WorkflowStartRequest {
    pub script: String,
    pub meta: Value,
    pub args: Option<Value>,
    pub subagent_provider: Option<String>,
    pub max_total_agents: Option<f64>,
    pub parent: AgentRef,
    pub signal: Option<AbortSignal>,
}

/// A holder-owned live run (`WorkflowRun`); `result` never fails.
pub trait WorkflowRun: Send + Sync {
    fn id(&self) -> String;
    fn meta(&self) -> Value;
    fn result(&self) -> BoxFuture<'static, WorkflowResult>;
    fn cancel(&self, reason: Option<String>);
    fn dispose(&self) -> BoxFuture<'static, ()>;
}

/// The `workflowEngine` service.
pub trait WorkflowEngine: Send + Sync {
    fn start(&self, request: WorkflowStartRequest) -> BoxFuture<'static, Result<Arc<dyn WorkflowRun>, StartError>>;
}

/// The stored form of `workflowEngine`.
pub type WorkflowEngineHandle = Arc<dyn WorkflowEngine>;

/// `ctx.workflowEngine`.
pub fn workflow_engine(ctx: &Context) -> Option<WorkflowEngineHandle> {
    ctx.get::<WorkflowEngineHandle>("workflowEngine").map(|engine| (*engine).clone())
}

/// `workflow/start` (emit).
pub struct WorkflowStartEvent;
impl Event for WorkflowStartEvent {
    const NAME: &'static str = "workflow/start";
    type Listener = dyn Fn(&WorkflowRunInfo) + Send + Sync;
}

/// `workflow/phase` (emit).
pub struct WorkflowPhaseEvent;
impl Event for WorkflowPhaseEvent {
    const NAME: &'static str = "workflow/phase";
    type Listener = dyn Fn(&WorkflowRunInfo, &str) + Send + Sync;
}

/// `workflow/log` (emit).
pub struct WorkflowLogEvent;
impl Event for WorkflowLogEvent {
    const NAME: &'static str = "workflow/log";
    type Listener = dyn Fn(&WorkflowRunInfo, &str) + Send + Sync;
}

/// `workflow/agent-start` (emit).
pub struct WorkflowAgentStartEvent;
impl Event for WorkflowAgentStartEvent {
    const NAME: &'static str = "workflow/agent-start";
    type Listener = dyn Fn(&WorkflowRunInfo, &WorkflowAgentInfo) + Send + Sync;
}

/// `workflow/agent-end` (emit).
pub struct WorkflowAgentEndEvent;
impl Event for WorkflowAgentEndEvent {
    const NAME: &'static str = "workflow/agent-end";
    type Listener = dyn Fn(&WorkflowRunInfo, &WorkflowAgentInfo) + Send + Sync;
}

/// `workflow/end` (emit): the result info (`WorkflowResultInfo`) without its value.
pub struct WorkflowEndEvent;
impl Event for WorkflowEndEvent {
    const NAME: &'static str = "workflow/end";
    type Listener = dyn Fn(&WorkflowRunInfo, &WorkflowResult) + Send + Sync;
}

/// `emitWorkflowEvent`: call every listener, containing and logging each failure.
pub fn emit_contained<L: ?Sized>(ctx: &Context, name: &str, listeners: Vec<Arc<L>>, call: impl Fn(&L)) {
    for listener in listeners {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(&listener)));
        if let Err(panic) = outcome {
            let rendered = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_else(|| "[unrenderable thrown value]".into());
            ctx.warn(format!("workflow: {name} listener threw: {rendered}"));
        }
    }
}

#[cfg(test)]
mod tests;
