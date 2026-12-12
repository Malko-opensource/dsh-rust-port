//! Folds over a Session's log: the Rust stand-in for the
//! `sessionProjections` units these packages register (`sandboxMode`,
//! `approvalState`, `permissions`).
//!
//! The host has no projection registry, so each read folds the supplied
//! handle's committed events (`snapshot_events`) from the start, exactly as a
//! projection unit replays them. A replayed (resumed) Session folds the same
//! way, which is the original's replay guarantee.
//!
//! A missing state and an unreadable log stay distinct. `snapshot_events`
//! cannot report a read failure (the live agent warns and skips an unreadable
//! row), so the fold checks that event sequence numbers are contiguous from 0
//! and fails on a gap. Callers fail closed on `Err` and never substitute a
//! default for it.
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind};
use crate::plugin_host::Context;
use crate::plugins::agent_loop::Agents;
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use crate::sqlite_sessions::{BufferedSessionEvents, SessionEventInput, SessionSurfaceOperation};
use crate::wire::WireText;
use serde_json::Value;
use std::sync::Arc;

/// One projection unit: its initial state, the event types it reads, and
/// its one-event transition.
pub(crate) trait Fold {
    type State: Default;
    const KINDS: &'static [&'static str];
    fn apply(state: &mut Self::State, event: &Value);
}

/// The committed events of `session` whose type is one of `kinds`, in
/// order. `Err` when the log has a sequence gap (an unreadable row).
pub(crate) fn events(session: &dyn AgentHandle, kinds: &[&str]) -> Result<Vec<Arc<Value>>, String> {
    let snapshot = session.snapshot_events(0, None);
    let mut out = Vec::new();
    for (index, event) in snapshot.into_iter().enumerate() {
        if event["seq"].as_u64() != Some(index as u64) {
            return Err(format!(
                "session \"{}\": the event log is unreadable at seq {index}",
                session.id()
            ));
        }
        if event["type"].as_str().is_some_and(|kind| kinds.contains(&kind)) {
            out.push(event);
        }
    }
    Ok(out)
}

/// Fold `session`'s log through `F`.
pub(crate) fn fold<F: Fold>(session: &dyn AgentHandle) -> Result<F::State, String> {
    let mut state = F::State::default();
    for event in events(session, F::KINDS)? {
        F::apply(&mut state, &event);
    }
    Ok(state)
}

/// The live Session one Remote call names (`ctx.sessions.get(sessionId)`):
/// the live agent's handle when one holds it (its appends notify
/// observers), else the writer the persistence host already has bound for
/// that id. Storage is never reopened; a persisted-only Session is `None`.
pub(crate) fn live_session(ctx: &Context, id: &str) -> Option<AgentRef> {
    if let Some(agent) = ctx.get::<Agents>("agents").and_then(|agents| agents.get(id)) {
        let handle: AgentRef = agent;
        return Some(handle);
    }
    let persistence = ctx.get::<SessionPersistence>("sessionPersistence")?;
    let session = persistence.live.bound(&WireText::from(id))?;
    Some(Arc::new(BoundSession {
        ctx: ctx.clone(),
        session,
    }))
}

/// A live Session held without an agent: its log reads and appends only.
struct BoundSession {
    ctx: Context,
    session: Arc<BufferedSessionEvents>,
}

impl BoundSession {
    /// Every logical row, header first.
    fn rows(&self) -> Vec<Value> {
        self.session
            .logical_events()
            .unwrap_or_default()
            .iter()
            .filter_map(|text| serde_json::from_str(text).ok())
            .collect()
    }
}

impl AgentHandle for BoundSession {
    fn id(&self) -> String {
        String::from_utf16_lossy(&self.session.id().0)
    }
    fn header(&self) -> Value {
        self.rows()
            .into_iter()
            .find(|row| row["type"] == "session")
            .unwrap_or(Value::Null)
    }
    fn cwd(&self) -> String {
        self.header()["cwd"].as_str().unwrap_or_default().to_owned()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(
        &self,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<u64, String> {
        let input = SessionEventInput {
            event_type: kind.into(),
            data: serde_json::value::to_raw_value(&data).map_err(|error| error.to_string())?,
            source_event_seqs,
            surface_op: surface_append.then_some(SessionSurfaceOperation::Append),
        };
        let committed = self.session.append(vec![input])?;
        committed
            .first()
            .and_then(|raw| serde_json::from_str::<Value>(raw.get()).ok())
            .and_then(|event| event["seq"].as_u64())
            .ok_or_else(|| "appended event has no sequence".into())
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Err(format!("session \"{}\" has no live agent", self.id()))
    }
    fn inject(&self, _message: Value) -> Result<(), String> {
        Err(format!("session \"{}\" has no live agent", self.id()))
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.snapshot_events(seq, Some(seq + 1)).pop()
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        let events: Vec<Arc<Value>> = self
            .rows()
            .into_iter()
            .filter(|row| row["type"] != "session")
            .map(Arc::new)
            .collect();
        let end = to.map_or(events.len(), |to| (to as usize).min(events.len()));
        events.get(from as usize..end).unwrap_or_default().to_vec()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

/// Every live agent, in registration order (`ctx.agents.list()`).
///
/// PENDING HOST API: `Agents::list() -> Vec<AgentRef>` (requested from the
/// spine). Until it lands the host cannot enumerate live agents, so this
/// returns none and an agent created before the presets plugin mounts is
/// pinned only by its next `agent/created`. Replace the body with
/// `ctx.get::<Agents>("agents").map(|agents| agents.list()).unwrap_or_default()`.
pub(crate) fn live_agents(_ctx: &Context) -> Vec<AgentRef> {
    Vec::new()
}
