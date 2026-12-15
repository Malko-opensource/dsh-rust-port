//! The subagent family (packages/subagent/*, pinned 841f76d).
//!
//! Design note (original → Rust):
//! - `@deepseek-ai/dsh-subagent` is the `subagents` capability seam: a
//!   named-provider registry, the activation manager that owns every child's
//!   execution, result delivery and release, durable discovery through
//!   parent-owned catalogs, and the browser-facing control faces. Its pure
//!   pieces live in their own modules, one per original source file.
//! - Host facts the spine does not expose yet are reached through
//!   [`interim_host`] only, so package code never derives them itself.
pub mod activation;
pub mod archive_admission;
pub mod assistant_output;
pub mod catalog;
pub mod child_agent;
pub mod consumed_work;
pub mod continuation_messages;
pub mod control;
pub mod depth;
pub mod descriptor;
pub mod error;
/// Node `path` in the host flavor: the fs packages' module.
use crate::plugins::fs::paths as host_paths;
pub mod interim_host;
pub mod json_schema;
pub mod lifecycle;
pub mod list_children;
pub mod manager;
pub mod model_selection;
pub mod names;
pub mod out_of_process;
pub mod projection;
pub mod providers;
pub mod service;
pub mod session_host_binding;
pub mod structured;
pub mod tool_control;
pub mod tool_list_models;
pub mod tool_model_selection;
pub mod tool_plugins;
pub mod tool_subagent;
pub mod types;
pub mod zod;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_manager;
#[cfg(test)]
mod tests_spine;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The runtime of one subagent-family package, if this build ports it.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    if name == session_host_binding::SESSION_QUERY_PACKAGE {
        return Some(Arc::new(session_host_binding::SessionQueryPlugin));
    }
    providers::plugin(name)
}
