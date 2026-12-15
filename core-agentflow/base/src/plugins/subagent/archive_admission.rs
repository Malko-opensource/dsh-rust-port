//! Archive admission for subagent trees
//! (packages/subagent/subagent/src/archive-admission.ts), installed in the
//! manager's owner scope.
//!
//! The workspace package is not ported, so this module defines the two
//! workspace events with their original names; the workspace port must
//! dispatch these types (the host keys listeners by name, then by type).
//! `agent/pre-step` rejects a step under an archived ancestor once a
//! `workspaceRegistry` ([`WorkspaceRegistryService`]) is provided; without
//! one it defers, as the original does.
use super::interim_host::{AgentRc, CancelKind, SubagentHost};
use super::manager::identity_of;
use crate::plugin_host::events::Event;
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::sync::Arc;
use std::collections::HashSet;

/// `headerAncestors(ctx, agent)`: the creator chain read from live headers.
pub fn header_ancestors(host: &dyn SubagentHost, agent: &AgentRc) -> Vec<String> {
    let mut ancestors = Vec::new();
    let mut visited: HashSet<String> = HashSet::from([agent.id()]);
    let mut header = agent.header();
    while header["origin"] == "subagent" {
        let Some(parent_id) = header["parentSession"].as_str().map(str::to_owned) else { break };
        if visited.contains(&parent_id) {
            break;
        }
        ancestors.push(parent_id.clone());
        visited.insert(parent_id.clone());
        let Some(parent) = host.agent(&parent_id) else { break };
        header = parent.header();
    }
    ancestors
}

/// `runningDescendants(sessionId)`.
pub fn running_descendants(
    host: &dyn SubagentHost,
    resident_ancestors: &dyn Fn(&AgentRc) -> Option<Vec<String>>,
    session_id: &str,
) -> Vec<AgentRc> {
    host.agents()
        .into_iter()
        .filter(|agent| {
            !agent.is_idle()
                && resident_ancestors(agent)
                    .unwrap_or_else(|| header_ancestors(host, agent))
                    .iter()
                    .any(|id| id == session_id)
        })
        .collect()
}

/// `describe(child, identity)`: one activity item.
pub fn describe(child: &AgentRc) -> Value {
    let label = identity_of(child).filter(|identity| child.is_own_seq(identity.seq)).and_then(|identity| identity.label);
    match label {
        None => json!({ "id": child.id() }),
        Some(label) => json!({ "id": child.id(), "label": label }),
    }
}

/// The `workspace/session-activity` contribution: prepended to `rest`.
pub fn session_activity(running: &[AgentRc], rest: Vec<Value>) -> Vec<Value> {
    if running.is_empty() {
        return rest;
    }
    let own = json!({ "kind": "subagent", "items": running.iter().map(describe).collect::<Vec<_>>() });
    std::iter::once(own).chain(rest).collect()
}

/// The `workspace/session-stop` listener: cancel running descendants.
pub fn session_stop(host: &dyn SubagentHost, running: &[AgentRc]) {
    for child in running {
        if let Err(error) = child.cancel(CancelKind::Parent, false) {
            host.warn(&format!(
                "subagent: cancelling \"{}\" for an archived Session failed: Error: {}",
                child.id(),
                error.message()
            ));
        }
    }
}

/// The rest of the `workspace/session-activity` waterfall.
pub type ActivityNext = Box<dyn FnOnce() -> BoxFuture<'static, Result<Vec<Value>, String>> + Send>;

/// `workspace/session-activity` (waterfall over `{ sessionId }`): the
/// activity rows that keep a Session from archiving.
pub struct WorkspaceSessionActivity;
impl Event for WorkspaceSessionActivity {
    const NAME: &'static str = "workspace/session-activity";
    type Listener = dyn Fn(String, ActivityNext) -> BoxFuture<'static, Result<Vec<Value>, String>> + Send + Sync;
}

/// `workspace/session-stop` (`{ sessionId }`): a Session is being archived.
pub struct WorkspaceSessionStop;
impl Event for WorkspaceSessionStop {
    const NAME: &'static str = "workspace/session-stop";
    type Listener = dyn Fn(&str) + Send + Sync;
}

/// `ctx.get('workspaceRegistry')?.archivedSessionIds`, as provided by the
/// workspace port.
pub struct WorkspaceRegistryService(pub Arc<dyn Fn() -> Vec<String> + Send + Sync>);

/// The archived ancestor test of the `agent/pre-step` hook.
pub fn archived_ancestor(ancestors: &[String], archived: Option<&[String]>) -> bool {
    archived.is_some_and(|archived| ancestors.iter().any(|id| archived.contains(id)))
}
