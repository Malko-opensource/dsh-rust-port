//! Agent lifecycle events dispatched by the agent loop (packages/core/agent,
//! packages/core/agent-loop `agentEvents`).
use super::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Event};
use serde_json::Value;
use std::sync::Arc;

/// Why an agent is announced (`SessionStartSource`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionStartSource {
    Startup,
    Resume,
    Clear,
    Compact,
}

impl SessionStartSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Startup => "startup",
            Self::Resume => "resume",
            Self::Clear => "clear",
            Self::Compact => "compact",
        }
    }
}

/// `agent/created` (serial): an agent and its Session exist and are being
/// announced, on creation and on resume alike (`AgentRegistry.announce`).
/// Listeners may append opening events and scope plugins to it; an error
/// rolls the agent back (it is removed and `agent/disposed` fires).
pub struct AgentCreated;
impl Event for AgentCreated {
    const NAME: &'static str = "agent/created";
    type Listener = dyn Fn(AgentRef) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

/// `session/created` (emit): `agents.create` materialized a new Session
/// (its header and any seed), before `setup` and `agent/created` run.
/// Resumed Sessions are not created. Receiver-filtered by the agent's id.
pub struct SessionCreated;
impl Event for SessionCreated {
    const NAME: &'static str = "session/created";
    /// The same `Fn(&AgentRef)` listener shape as `agent/disposed`.
    type Listener = <AgentDisposed as Event>::Listener;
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
    /// `startsRequestSeries` of the entered decision: a listener that enters
    /// a step which starts a new request series sets it (the goal round
    /// driver). Kept beside the decision so listeners that rebuild
    /// `Enter { messages }` keep it, as the original's spreads do.
    pub starts_request_series: std::sync::atomic::AtomicBool,
}

/// A step proposal: enter with these model-visible messages, or reject.
pub enum PreStepDecision {
    Enter { messages: Vec<Value> },
    Reject,
}

pub type PreStepNext =
    Box<dyn FnOnce() -> BoxFuture<'static, Result<PreStepDecision, String>> + Send>;

/// `agent/pre-step` (waterfall).
pub struct AgentPreStep;
impl Event for AgentPreStep {
    const NAME: &'static str = "agent/pre-step";
    type Listener = dyn Fn(Arc<PreStep>, PreStepNext) -> BoxFuture<'static, Result<PreStepDecision, String>>
        + Send
        + Sync;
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
    type Listener =
        dyn Fn(AgentRef, u64, Signal) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

/// `agent/status` (emit): an agent became `running` or `idle`.
pub struct AgentStatus;
impl Event for AgentStatus {
    const NAME: &'static str = "agent/status";
    type Listener = dyn Fn(&AgentRef, &str) + Send + Sync;
}

/// `agent/error` (emit): a step failed at its live boundary; `turn`, `step`
/// and the error text.
pub struct AgentError;
impl Event for AgentError {
    const NAME: &'static str = "agent/error";
    type Listener = dyn Fn(&AgentRef, u64, u64, &str) + Send + Sync;
}

/// `agent/disposed` (emit): the agent left its registry.
///
/// It also marks the end of the agent's Session for plugins that key state
/// by Session id (the original's `session/disposed`): the plugin host binds
/// a Session only to its Agent, and `Agent::run_teardown` closes the writer,
/// emits this, then releases the binding (`SessionSignal::Disposed`) with no
/// other step between them (test
/// `agent_loop::tests::lifecycle::disposal_closes_then_announces_then_releases`).
/// Listeners still read the closed Session's final log here. Difference: a
/// create/resume rollback releases a Session whose Agent was never announced
/// without this event (the original still emits `session/disposed` there).
pub struct AgentDisposed;
impl Event for AgentDisposed {
    const NAME: &'static str = "agent/disposed";
    type Listener = dyn Fn(&AgentRef) + Send + Sync;
}

/// `agent/inbox/inserted` (emit): a message entered a pending list.
pub struct AgentInboxInserted;
impl Event for AgentInboxInserted {
    const NAME: &'static str = "agent/inbox/inserted";
    type Listener = dyn Fn(&AgentRef, &Value) + Send + Sync;
}

/// `agent/inbox/claimed` (emit): a step claimed a message for `turn`.
pub struct AgentInboxClaimed;
impl Event for AgentInboxClaimed {
    const NAME: &'static str = "agent/inbox/claimed";
    type Listener = dyn Fn(&AgentRef, &Value, u64) + Send + Sync;
}

/// `agent/inbox/discarded` (emit): a pending message was canceled.
pub struct AgentInboxDiscarded;
impl Event for AgentInboxDiscarded {
    const NAME: &'static str = "agent/inbox/discarded";
    type Listener = dyn Fn(&AgentRef, &Value) + Send + Sync;
}

/// The failure of one model request (`agent/request-error` input).
pub struct RequestError {
    pub agent: AgentRef,
    pub turn: u64,
    pub step: u64,
    pub provider: String,
    /// The provider failure (`{code, message, ...}`).
    pub failure: Value,
    /// The retry policy of the adapter registration that served the failed
    /// request (`retryPolicy`), when it has one.
    pub retry_policy: Option<Value>,
    pub signal: Signal,
}

/// What a request-error listener decides; `None` lets the step fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestErrorAction {
    Retry,
}

/// `agent/assistant-stream` (emit): one live frame of a model attempt, in the
/// original `AssistantStreamFrame` wire shape: `{type:"start", attemptId,
/// revision, turn, step}`, `{type:"chunk", attemptId, revision, index, time,
/// chunk}` or `{type:"end", attemptId, revision, index, outcome}` with
/// `outcome` `{kind:"committed", eventType, seq}` (published after that
/// durable event commits) or `{kind:"abandoned"}`. `attemptId` is
/// `"<sessionId>:<n>"`; `revision` is monotone per agent lifecycle.
/// Receiver-filtered by the agent's id.
pub struct AgentAssistantStream;
impl Event for AgentAssistantStream {
    const NAME: &'static str = "agent/assistant-stream";
    type Listener = dyn Fn(&AgentRef, &Value) + Send + Sync;
}

/// `agent/request-error` (waterfall): after a failed attempt is recorded,
/// decide whether the step retries the request.
pub struct AgentRequestError;
impl Event for AgentRequestError {
    const NAME: &'static str = "agent/request-error";
    type Listener = crate::plugin_host::events::Waterfall<RequestError, Option<RequestErrorAction>>;
}

/// `AgentOptions`: the live route fallback and loop limits of one agent.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent_depth: Option<u64>,
}

/// `ModelSelection`: a provider route, its model and an optional effort.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSelection {
    pub provider: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
}

/// `meta` of `agents.create`: the header facts of a new Session.
#[derive(Clone, Debug, Default)]
pub struct AgentMeta {
    pub cwd: Option<String>,
    pub parent_session: Option<String>,
    pub is_seeded: bool,
    pub origin: Option<String>,
    pub delegation_depth: u64,
    pub agent_preset: Option<String>,
}

/// `setup(agentCtx, agent)`: runs inside publication, after the Session is
/// announced and before the agent is registered and `agent/created` runs.
/// Registrations made through `agentCtx` are agent-scoped (receiver = id)
/// and withdrawn when the agent disposes. A failure rolls creation back.
pub type AgentSetup = Box<
    dyn FnOnce(
            crate::plugin_host::Context,
            AgentRef,
        ) -> crate::plugin_host::BoxFuture<'static, Result<(), String>>
        + Send,
>;

/// `CreateAgentOptions`.
#[derive(Default)]
pub struct CreateAgentOptions {
    pub session_id: String,
    pub meta: AgentMeta,
    /// Fork-inherited prefix length of a seeded Session.
    pub inherited_event_count: Option<u64>,
    /// Committed events the new Session starts with (their own seqs 0..n).
    pub seed: Option<Vec<Value>>,
    /// `parentSource: { sessionId, endSeq }` (recorded; the seed is stored
    /// as a copy, see the module note).
    pub parent_source: Option<(String, u64)>,
    pub agent_options: AgentOptions,
    pub signal: Option<Signal>,
    pub setup: Option<AgentSetup>,
}

/// `ResumeAgentOptions`.
#[derive(Default)]
pub struct ResumeAgentOptions {
    pub session_id: String,
    pub agent_options: AgentOptions,
    pub signal: Option<Signal>,
    pub setup: Option<AgentSetup>,
}

/// `TurnBoundaryProjection` (core/agent projection.ts, ask 22): the turn
/// and step positions recorded in a Session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TurnBoundary {
    /// Seq of the open turn's `turn/start`, or `None` between turns.
    pub open_turn_start_seq: Option<u64>,
    /// Seq of the latest `step/start`.
    pub last_step_start_seq: Option<u64>,
    /// The latest step boundary: (`"start"` or `"end"`, seq).
    pub last_step_boundary: Option<(&'static str, u64)>,
    /// Turn number of the latest `turn/start`; 0 before the first turn.
    pub last_turn: u64,
}

impl TurnBoundary {
    /// Fold one committed event (the projection's `apply`).
    pub fn apply(&mut self, event: &serde_json::Value) {
        let seq = event["seq"].as_u64();
        match event["type"].as_str().unwrap_or_default() {
            "turn/start" => {
                self.open_turn_start_seq = seq;
                self.last_turn = event["data"]["turn"].as_u64().unwrap_or(0);
            }
            "turn/end" => self.open_turn_start_seq = None,
            "step/start" => {
                self.last_step_start_seq = seq;
                self.last_step_boundary = seq.map(|seq| ("start", seq));
            }
            "step/end" => self.last_step_boundary = seq.map(|seq| ("end", seq)),
            _ => {}
        }
    }

    /// The projection state as the original's JSON.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "openTurnStartSeq": self.open_turn_start_seq,
            "lastStepStartSeq": self.last_step_start_seq,
            "lastStepBoundary": self.last_step_boundary.map(|(kind, seq)| serde_json::json!({"kind": kind, "seq": seq})),
            "lastTurn": self.last_turn,
        })
    }
}

#[cfg(test)]
mod turn_boundary_tests {
    use super::TurnBoundary;
    use serde_json::json;

    /// Ask 22: the fold matches turnBoundaryProjectionDefinition.
    #[test]
    fn turn_boundary_folds_turn_and_step_events() {
        let mut boundary = TurnBoundary::default();
        assert_eq!(
            boundary.to_json(),
            json!({"openTurnStartSeq": null, "lastStepStartSeq": null, "lastStepBoundary": null, "lastTurn": 0})
        );
        for event in [
            json!({"type": "turn/start", "seq": 3, "data": {"turn": 2}}),
            json!({"type": "step/start", "seq": 4, "data": {}}),
            json!({"type": "step/end", "seq": 7, "data": {}}),
        ] {
            boundary.apply(&event);
        }
        assert_eq!(
            boundary.to_json(),
            json!({"openTurnStartSeq": 3, "lastStepStartSeq": 4, "lastStepBoundary": {"kind": "end", "seq": 7}, "lastTurn": 2})
        );
        boundary.apply(&json!({"type": "turn/end", "seq": 8, "data": {}}));
        assert_eq!(boundary.open_turn_start_seq, None);
        assert_eq!(boundary.last_turn, 2);
        assert_eq!(boundary.last_step_boundary, Some(("end", 7)));
    }
}
