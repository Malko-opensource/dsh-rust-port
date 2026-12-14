//! The Agent Teams packages (packages/team/*, pinned 841f76d).
//!
//! Design note (original → Rust):
//! - `@deepseek-ai/dsh-agent-team` provides `agentTeams`: a Team is the
//!   subagent tree under one root Session (the Lead). Its saved mode
//!   (`team/mode`) and shared task DAG (`team/task`, whole snapshots with
//!   compare-and-set revisions) live only in the Lead's log and are read
//!   through the `agentTeam` Session projection ([`projection`]). Task
//!   commands are serialized per Lead in call order ([`journal`]) and
//!   committed by append plus flush ([`task_board`]).
//! - `@deepseek-ai/dsh-tool-agent-team` shows the four `team_task_*` tools
//!   and the `team:policy` guidance to the Agents of trees in Team mode
//!   ([`tool`]).
//! - Subagent-tree facts (`rootOf`, `namesOf`, `listDescendants`,
//!   `resolveName`) come from the ported `subagents` service through one
//!   seam ([`host::TeamTree`]).
pub mod error;
pub mod host;
pub mod journal;
pub mod projection;
pub mod service;
pub mod task_board;
pub mod task_graph;
pub mod task_view;
pub mod tool;
pub mod types;
pub mod validation;

#[cfg(test)]
mod testkit;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_host;
#[cfg(test)]
mod tests_tool;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The runtime of one Agent Teams package.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        service::PACKAGE => Some(Arc::new(service::AgentTeamPlugin)),
        tool::PACKAGE => Some(Arc::new(tool::ToolAgentTeamPlugin)),
        _ => None,
    }
}
