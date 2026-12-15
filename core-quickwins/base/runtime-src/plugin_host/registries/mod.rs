//! Registries the original plugins provide as services. Each registry keeps
//! its entries with the fiber that registered them, so a registration is
//! withdrawn when its plugin unloads, and every request and dispatch reads
//! the live registrations.
pub mod agents;
pub mod commands;
pub mod connection;
pub mod llm;
pub mod projections;
pub mod skills;
pub mod system_prompt;
pub mod tool_outputs;
pub mod tool_step;
pub mod tools;
pub mod working_directory;

use super::{BoxFuture, Context};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::watch;

/// What tools, commands and hooks may do with the agent they serve.
pub trait AgentHandle: Send + Sync {
    /// Session id.
    fn id(&self) -> String;
    /// Session header as persisted.
    fn header(&self) -> Value;
    /// Current working directory of the session.
    fn cwd(&self) -> String;
    /// The agent-scoped context.
    fn context(&self) -> Context;
    /// Append one Session event; returns its sequence number.
    fn append(
        &self,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<u64, String>;
    /// The model-visible messages (`session.deriveMessages()`).
    fn messages(&self) -> Result<Vec<Value>, String>;
    /// Queue a message for the next step without waking the agent (`agent.inject`).
    fn inject(&self, message: Value) -> Result<(), String>;
    /// The committed event at `seq` (`session.eventAt`).
    fn event_at(&self, seq: u64) -> Option<Arc<Value>>;
    /// Committed events in `[from, to)`; `to` defaults to the current end
    /// (`session.snapshotEvents`). Earlier snapshots stay valid after appends.
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>>;
    /// `idle` or `running` (`agent.status`).
    fn status(&self) -> AgentStatusKind;
    /// Why the agent was last announced (the `source` of `agent/created`).
    fn start_source(&self) -> agents::SessionStartSource {
        agents::SessionStartSource::Startup
    }
    /// Length of the fork-inherited prefix of the log
    /// (`session.inheritedEventCount`); 0 for an unforked Session.
    fn inherited_event_count(&self) -> u64 {
        0
    }
    /// Why the current activity's signal fired (its abort reason); `None`
    /// while it has not.
    fn cancel_cause(&self) -> Option<crate::agent_inbox_driver::CancelCause> {
        None
    }
    /// The activity's own abort signal (`phase.abort.signal`) when `signal`
    /// is this agent's activity cancellation: it aborts within
    /// `agent.cancel`, before the boolean view's waiters can run. `None`
    /// for any other signal, and for agents without one.
    fn activity_signal(&self, signal: &Signal) -> Option<crate::plugins::shell::signal::AbortSignal> {
        let _ = signal;
        None
    }
    /// `agent.session.requestContext()` (ask A5): the latest bound request
    /// route (`request/context`: provider, model, contextWindow?,
    /// systemPromptUpdate?), `None` before the first request.
    fn request_context(&self) -> Option<Value> {
        None
    }
    /// `agent.followup(message)`: queue for the next turn and wake.
    fn followup(&self, message: Value) -> Result<(), String> {
        let _ = message;
        Err("agent.followup is not supported by this agent".to_owned())
    }
    /// `agent.steer(message)`: queue for the next step and wake.
    fn steer(&self, message: Value) -> Result<(), String> {
        let _ = message;
        Err("agent.steer is not supported by this agent".to_owned())
    }
    /// `agent.cancel(cause, { keepInbox })`.
    fn cancel(
        &self,
        cause: crate::agent_inbox_driver::CancelCause,
        keep_inbox: bool,
    ) -> Result<(), String> {
        let _ = (cause, keep_inbox);
        Err("agent.cancel is not supported by this agent".to_owned())
    }
    /// `agent.whenIdle()`.
    fn when_idle(&self) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
    /// `session.seq`: the next sequence number.
    fn seq(&self) -> u64 {
        0
    }
    /// `agent.options`.
    fn options(&self) -> agents::AgentOptions {
        agents::AgentOptions::default()
    }
    /// `agent.model.current()`: the recorded selection, else the options' route.
    fn model_current(&self) -> Option<agents::ModelSelection> {
        None
    }
    /// `agent.model.select(selection)`: record a selection (a no-op when it
    /// equals the recorded one).
    fn model_select(&self, selection: &agents::ModelSelection) -> Result<(), String> {
        let _ = selection;
        Err("agent.model.select is not supported by this agent".to_owned())
    }
    /// `ctx.sessions.flush(session)`: whether a durability listener ran.
    fn flush(&self) -> BoxFuture<'static, Result<bool, String>> {
        Box::pin(async { Ok(false) })
    }
    /// `agent.runMaintenance(task)`: run one non-turn task from the true idle
    /// phase. Waking input stays queued until it settles (status stays
    /// `idle`); `cancel` aborts its signal. Fails at once when the agent
    /// already has active work.
    fn run_maintenance(&self, job: MaintenanceJob) -> BoxFuture<'static, Result<Value, String>> {
        let _ = job;
        Box::pin(async { Err("runMaintenance is not supported by this agent".to_owned()) })
    }
    /// Append one event only if the log still has `expected` events (its
    /// next seq is `expected`): the check and the write are atomic.
    /// `Ok(None)` when another append came first.
    fn append_if_seq(
        &self,
        expected: u64,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<Option<u64>, String> {
        let _ = (expected, kind, data, source_event_seqs, surface_append);
        Err("appendIfSeq is not supported by this agent".to_owned())
    }
}

/// An agent's lifecycle state (`AgentStatus` in packages/core/agent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentStatusKind {
    /// No driver is active.
    Idle,
    /// From waking input until the driver drains.
    Running,
}

impl AgentStatusKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
        }
    }
}

pub type AgentRef = Arc<dyn AgentHandle>;

/// A cancellation signal that turns true once.
pub type Signal = watch::Receiver<bool>;

/// A maintenance task: receives the maintenance signal.
pub type MaintenanceJob =
    Box<dyn FnOnce(Signal) -> BoxFuture<'static, Result<Value, String>> + Send>;

/// A signal that never fires.
pub fn never() -> Signal {
    let (sender, receiver) = watch::channel(false);
    std::mem::forget(sender);
    receiver
}

/// Resolve when `signal` fires; never when it cannot.
pub async fn aborted(signal: &mut Signal) {
    if signal.wait_for(|value| *value).await.is_err() {
        std::future::pending::<()>().await;
    }
}
