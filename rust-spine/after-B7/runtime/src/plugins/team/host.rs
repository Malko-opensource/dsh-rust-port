//! The host facts the Team packages read, behind one seam.
//!
//! - [`TeamTree`] — `ctx.subagents.rootOf / namesOf(...).self /
//!   listDescendants / resolveName`, and the tool invocation's own calling
//!   agent. Production: [`RuntimeTree`] over the ported `subagents` service.
//! - [`append`] / [`flush`] — `session.append` and `ctx.sessions.flush`
//!   (the Rust host has no `sessions` service: an agent flushes its own
//!   Session through `AgentHandle::flush`).
use super::projection::{apply_event, empty_team_state, TeamProjectionDefinition, TeamProjectionState};
use crate::plugin_host::registries::projections::ProjectionHandle;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use crate::plugins::subagent::error::Failure;
use crate::plugins::subagent::interim_host::AgentRc;
use crate::plugins::subagent::service::SubagentRuntime;
use serde_json::Value;
use std::sync::Arc;

/// The subagent-tree facts Team commands read (`ctx.subagents`).
pub trait TeamTree: Send + Sync {
    /// The invocation's own agent (`exec.agent`), never a lookup by id.
    fn caller(&self, agent: &AgentRef) -> AgentRc;
    /// `rootOf(caller)`: the exact live tree root; `UNAUTHORIZED` otherwise.
    fn root_of(&self, caller: &AgentRc) -> Result<AgentRc, Failure>;
    /// `namesOf(agent).self`.
    fn self_name(&self, agent: &AgentRc) -> Result<String, Failure>;
    /// `listDescendants(rootId, signal)`.
    fn list_descendants(&self, root_id: &str, signal: Option<Signal>) -> BoxFuture<'static, Result<Vec<Value>, Failure>>;
    /// `resolveName(caller, name, signal)`.
    fn resolve_name(&self, caller: &AgentRc, name: &str, signal: Signal) -> BoxFuture<'static, Result<String, Failure>>;
}

/// [`TeamTree`] over the `subagents` service.
pub struct RuntimeTree(pub Arc<SubagentRuntime>);

impl TeamTree for RuntimeTree {
    fn caller(&self, agent: &AgentRef) -> AgentRc {
        self.0.host().caller(agent)
    }
    fn root_of(&self, caller: &AgentRc) -> Result<AgentRc, Failure> {
        self.0.root_of(caller)
    }
    fn self_name(&self, agent: &AgentRc) -> Result<String, Failure> {
        self.0.names_of(agent).map(|names| names.self_name)
    }
    fn list_descendants(&self, root_id: &str, signal: Option<Signal>) -> BoxFuture<'static, Result<Vec<Value>, Failure>> {
        let (runtime, root_id) = (self.0.clone(), root_id.to_owned());
        Box::pin(async move { runtime.list_descendants(&root_id, signal).await })
    }
    fn resolve_name(&self, caller: &AgentRc, name: &str, signal: Signal) -> BoxFuture<'static, Result<String, Failure>> {
        let (runtime, caller, name) = (self.0.clone(), caller.clone(), name.to_owned());
        Box::pin(async move { runtime.resolve_name(&caller, &name, signal).await })
    }
}

/// `session.append(type, data)` on the agent's own Session.
pub fn append(agent: &AgentRc, kind: &str, data: Value) -> Result<u64, Failure> {
    match agent.handle() {
        Some(handle) => handle.append(kind, data, None, false).map_err(Failure::Other),
        None => agent.append(kind, data),
    }
}

/// `ctx.sessions.flush(session)`: whether a durability listener took part.
pub fn flush(agent: &AgentRc) -> BoxFuture<'static, Result<bool, Failure>> {
    match agent.handle() {
        Some(handle) => {
            let flushing = handle.flush();
            Box::pin(async move { flushing.await.map_err(Failure::Other) })
        }
        None => agent.flush(),
    }
}

/// `projection.stateOf(agent.session)`: through the registered
/// `sessionProjections` unit for a spine agent, else a fold of its log.
pub fn state_of(handle: Option<&ProjectionHandle<TeamProjectionDefinition>>, agent: &AgentRc) -> TeamProjectionState {
    if let (Some(projection), Some(spine)) = (handle, agent.handle()) {
        return projection.state_of(&*spine);
    }
    let header = agent.header();
    let mut state = empty_team_state(header["id"].as_str().unwrap_or_default(), agent.inherited_event_count());
    for event in agent.snapshot_events() {
        state = apply_event(&state, &event);
    }
    state
}
