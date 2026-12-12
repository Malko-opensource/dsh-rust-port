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
pub mod assistant_output;
pub mod catalog;
pub mod child_agent;
pub mod consumed_work;
pub mod continuation_messages;
pub mod control;
pub mod depth;
pub mod descriptor;
pub mod error;
pub mod lifecycle;
pub mod model_selection;
pub mod names;
pub mod out_of_process;
pub mod projection;
pub mod tool_model_selection;
pub mod types;
pub mod zod;

#[cfg(test)]
mod tests;

use crate::plugin_host::fiber::Plugin;
use std::sync::Arc;

/// The runtime of one subagent-family package, if this build ports it.
pub fn plugin(_name: &str) -> Option<Arc<dyn Plugin>> {
    None
}
