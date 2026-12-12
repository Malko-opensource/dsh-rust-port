//! Agent lifecycle events dispatched by the agent loop (packages/core/agent,
//! packages/core/agent-loop `agentEvents`).
use super::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Event};
use serde_json::Value;
use std::sync::Arc;

/// `agent/created` (serial): an agent and its Session exist; listeners may
/// append opening events and scope plugins to it.
pub struct AgentCreated;
impl Event for AgentCreated {
    const NAME: &'static str = "agent/created";
    type Listener = dyn Fn(AgentRef) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

/// `session/event` (emit): one event was appended to an agent's Session.
pub struct SessionEvent;
impl Event for SessionEvent {
    const NAME: &'static str = "session/event";
    type Listener = dyn Fn(&AgentRef, &Value) + Send + Sync;
}

/// The input of one proposed step.
pub struct PreStep {
    pub agent: AgentRef,
    pub turn: u64,
    pub step: u64,
    /// Claimed inbox messages.
    pub messages: Vec<Value>,
    pub provider: String,
    pub model: String,
    pub signal: Signal,
}

/// A step proposal: enter with these model-visible messages, or reject.
pub enum PreStepDecision {
    Enter { messages: Vec<Value> },
    Reject,
}

pub type PreStepNext = Box<dyn FnOnce() -> BoxFuture<'static, Result<PreStepDecision, String>> + Send>;

/// `agent/pre-step` (waterfall).
pub struct AgentPreStep;
impl Event for AgentPreStep {
    const NAME: &'static str = "agent/pre-step";
    type Listener =
        dyn Fn(Arc<PreStep>, PreStepNext) -> BoxFuture<'static, Result<PreStepDecision, String>> + Send + Sync;
}

/// Compose the `agent/pre-step` waterfall around `inner`: the first
/// registered listener is outermost.
pub fn pre_step_chain(
    listeners: Vec<Arc<<AgentPreStep as Event>::Listener>>,
    input: Arc<PreStep>,
    inner: PreStepNext,
) -> BoxFuture<'static, Result<PreStepDecision, String>> {
    let mut next = inner;
    for listener in listeners.into_iter().rev() {
        let input = input.clone();
        let rest = next;
        next = Box::new(move || listener(input, rest));
    }
    next()
}

/// `agent/turn-stopping` (serial): the turn has no further step queued.
pub struct AgentTurnStopping;
impl Event for AgentTurnStopping {
    const NAME: &'static str = "agent/turn-stopping";
    type Listener = dyn Fn(AgentRef, u64, Signal) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

/// `agent/status` (emit): an agent became `running` or `idle`.
pub struct AgentStatus;
impl Event for AgentStatus {
    const NAME: &'static str = "agent/status";
    type Listener = dyn Fn(&AgentRef, &str) + Send + Sync;
}
