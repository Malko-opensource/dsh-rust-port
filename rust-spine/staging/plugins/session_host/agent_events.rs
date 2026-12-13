//! The session host's spine Agent listeners (integrator ask 26).
//!
//! Spine Agents (`plugins::agent_loop`) are not entered into `LiveAgents`; they
//! report through the plugin-host events. This module feeds those events into
//! the [`SessionSignals`] hub, which `session/follow` and the `api-session/*`
//! forwarder already consume:
//! - `agent/assistant-stream` → the Session's assistant accumulator and the
//!   followers' cursorless frames (`history/assistant-stream.ts`
//!   `SessionAssistantStreamsListener` and `AssistantStreamListener`);
//! - `agent/disposed` → drops the accumulator and republishes availability;
//! - `agent/created`, `agent/status`, `agent/error` → `api-session/added`,
//!   `api-session/status`, `api-session/error` (`index.ts` `initialize`).
//!
//! Durable `session/created` / `session/event` / `session/disposed` come from
//! the shared `LiveSqliteSessions` once its hub is set
//! (`LiveSqliteSessions::set_signals`).
use crate::{
    plugin_host::{
        registries::{
            agents::{AgentAssistantStream, AgentCreated, AgentDisposed, AgentError, AgentStatus},
            AgentRef,
        },
        Context, Effect,
    },
    plugin_host::registries::AgentStatusKind,
    plugins::session_persistence_jsonl::SessionPersistence,
    session_events::{SessionSignal, SessionSignals},
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
};
use serde_json::Value;
use std::sync::Arc;

fn session_id(agent: &AgentRef) -> WireText {
    WireText::from(agent.id().as_str())
}

/// The Agent Session's committed event count (`agent.session.seq`), read
/// only for a start frame, the one frame whose wire form and baseline carry
/// the durable cursor.
fn session_seq(agent: &AgentRef, frame: &Value) -> u64 {
    if frame["type"] == "start" {
        agent.snapshot_events(0, None).len() as u64
    } else {
        0
    }
}

/// Register the listeners on `ctx` (global, like the original's
/// `{ global: true }`); the returned effects remove them. `live` is the
/// store the Agents' Sessions are bound in; `agent/created` and
/// `agent/disposed` capture their summary from it when they fire.
pub fn listen(ctx: &Context, signals: Arc<SessionSignals>, live: Arc<LiveSqliteSessions>) -> Result<Vec<Effect>, String> {
    let mut effects = Vec::new();
    effects.push(ctx.on::<AgentAssistantStream>(Arc::new({
        let signals = signals.clone();
        move |agent: &AgentRef, frame: &Value| {
            if let Err(error) = signals.publish_assistant_value(&session_id(agent), session_seq(agent, frame), frame) {
                eprintln!("session-controller: assistant stream frame for \"{}\" ignored: {error}", agent.id());
            }
        }
    }))?);
    effects.push(ctx.on::<AgentDisposed>(Arc::new({
        let (signals, live) = (signals.clone(), live.clone());
        move |agent: &AgentRef| {
            let id = session_id(agent);
            let session = live.agent_session(&id, None, None);
            signals.publish(SessionSignal::AgentDisposed { id, session })
        }
    }))?);
    effects.push(ctx.on::<AgentCreated>(Arc::new({
        let signals = signals.clone();
        move |agent: AgentRef| {
            let id = session_id(&agent);
            let session = live.agent_session(&id, None, Some(agent.status() == AgentStatusKind::Running));
            signals.publish(SessionSignal::AgentCreated { id, session });
            Box::pin(async { Ok(()) }) as crate::plugin_host::BoxFuture<'static, Result<(), String>>
        }
    }))?);
    effects.push(ctx.on::<AgentStatus>(Arc::new({
        let signals = signals.clone();
        move |agent: &AgentRef, status: &str| {
            signals.publish(SessionSignal::Status { id: session_id(agent), running: status == "running" })
        }
    }))?);
    effects.push(ctx.on::<AgentError>(Arc::new(move |agent: &AgentRef, _turn: u64, _step: u64, error: &str| {
        signals.publish(SessionSignal::Error { id: session_id(agent), message: error.to_owned() })
    }))?);
    Ok(effects)
}

impl super::SessionHost {
    /// Compose the host with a plugin-host root that mounts
    /// `@deepseek-ai/dsh-session-persistence-jsonl` and the spine Agents
    /// (integrator ask 26): the host reads that service's store and its one
    /// live store (`sessionPersistence.live`), publishes its signals there,
    /// and listens
    /// to the Agents' events. Returns the listener effects; dropping them is
    /// the caller's unload.
    pub fn attach_spine(&mut self, ctx: &Context) -> Result<Vec<Effect>, String> {
        let persistence = ctx
            .get::<SessionPersistence>("sessionPersistence")
            .ok_or("session-controller: sessionPersistence is not provided")?;
        let signals = self.signals.get_or_insert_with(|| Arc::new(SessionSignals::default())).clone();
        persistence.live.set_signals(signals.clone())?;
        self.store = persistence.store.clone();
        self.live = Some(persistence.live.clone());
        // Client-visible units registered on the plugin host's
        // `sessionProjections` reach clients through this host's projection
        // registry (snapshots, history pages, observeProjections, control).
        if let (Some(registry), Some(projections)) = (
            self.projections.take(),
            ctx.get::<crate::plugin_host::registries::projections::SessionProjections>("sessionProjections"),
        ) {
            self.projections = Some(registry.with_live(projections));
        }
        listen(ctx, signals, persistence.live.clone())
    }
}
