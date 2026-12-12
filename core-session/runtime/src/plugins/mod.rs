//! Native ports of the original plugin packages, mounted through
//! [`crate::plugin_host`].
//!
//! Design note (original 841f76d → Rust):
//! - Each module ports one package (or a package and the loop it owns) as a
//!   [`Plugin`] whose `apply` registers through the host API only: services
//!   with `ctx.provide`, registrations in the registries of
//!   `plugin_host::registries`, listeners with `ctx.on`. Nothing reads the
//!   profile tree directly; the loader hands each plugin its own resolved
//!   configuration.
//! - Fully ported: `dsh-tools`, `dsh-commands`, `dsh-system-prompt`,
//!   `dsh-llm`, `dsh-skill`, `dsh-deepseek-llm-api-extensions` (accept
//!   hooks only), `dsh-agent` with `dsh-agent-loop` (on the reused
//!   `agent_inbox_driver`, `BufferedSessionEvents`, `step_request` and
//!   `runtime_context`), `dsh-session-persistence-jsonl` (on the reused
//!   `SessionStore` and `LiveSqliteSessions`), `dsh-llm-replay`.
//! - Interim ports ([`interim`]) keep captured data or a narrowed behavior
//!   until their packages are ported; each still registers through the host.
pub mod agent_loop;
pub mod fs;
pub mod attachments;
pub mod agentflow;
pub mod spill;
#[path = "/Volumes/Backup/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/mod.rs"]
pub mod shell;
pub mod permissions;
pub mod session;
pub mod captured;
pub mod core;
pub mod interim;
pub mod llm_replay;
pub mod session_persistence_jsonl;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::loader::Catalog;
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

/// A plugin defined by a function, its package name and its injections.
pub struct FnPlugin {
    pub name: &'static str,
    pub inject: &'static [&'static str],
    pub apply: fn(&Context, Value) -> Result<(), String>,
}

impl Plugin for FnPlugin {
    fn name(&self) -> &str {
        self.name
    }
    fn inject(&self) -> Inject {
        Inject::required(self.inject)
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        (self.apply)(ctx, config)
    }
}

/// Packages this build runs natively.
pub struct NativeCatalog;

fn native(name: &str) -> Option<Arc<dyn Plugin>> {
    if let Some(plugin) = core::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = agent_loop::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = session_persistence_jsonl::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = llm_replay::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = attachments::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = fs::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = session::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = interim::plugin(name) {
        return Some(plugin);
    }
    captured::plugin(name)
}

impl Catalog for NativeCatalog {
    fn resolve(&self, _ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
        native(name).ok_or_else(|| format!("package {name} has no runtime in this build"))
    }
}

/// Virtual root of packaged (embedded) package files. Paths under it name
/// package resources, never the file system.
pub(crate) const PACKAGED_ROOT: &str = "/$dsh-packaged";

/// Current wall-clock time in milliseconds.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// A random UUID v4 string.
pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
