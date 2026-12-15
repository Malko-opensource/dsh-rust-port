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
pub mod action_cards;
pub mod ask_cordis;
pub mod agent_loop;
pub mod session_host;
pub mod agentflow;
pub mod attachments;
pub mod captured;
pub mod client_hmr;
pub mod context;
pub mod core;
pub mod fs;
pub mod hmr;
pub mod interim;
pub mod leaves2;
pub mod llm_replay;
pub mod llm_deepseek;
pub mod mcp;
pub mod credentials;
pub mod permissions;
pub mod plugin_inventory;
pub mod plugin_manager;
pub mod recommendations;
pub mod schedule;
pub mod session;
pub mod session_persistence_jsonl;
pub mod shell;
pub mod skill;
pub mod spill;
pub mod storage;
pub mod subagent;
pub mod team;
pub mod subprocess_terminal;
pub mod terminal;
pub mod terminal_controller;
pub mod terminal_sessions;
pub mod ptc;
pub mod web;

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
    served(name, true)
}

/// [`NativeCatalog`] without the captured contributions (recorded tool
/// schemas without handlers and their guidance), so a root that talks to a
/// real model (the desktop) never offers them. Interim ports stay: each
/// serves its narrowed runtime through real handlers.
pub fn ported(name: &str) -> Option<Arc<dyn Plugin>> {
    served(name, false)
}

/// Whether [`NativeCatalog`] serves `name` only through a captured
/// contribution (recorded shapes).
pub fn recorded_only(name: &str) -> bool {
    ported(name).is_none() && native(name).is_some()
}

fn served(name: &str, recorded: bool) -> Option<Arc<dyn Plugin>> {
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
    if let Some(plugin) = llm_deepseek::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = attachments::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = fs::plugin(name) {
        return Some(plugin);
    }
    // Held: dsh-plan-mode. Its port registers `exit_plan_mode` in every
    // request header, which the recorded SDK headers do not list (replay
    // text-turn header diff); back to agentflow.
    if name != "@deepseek-ai/dsh-plan-mode" {
        if let Some(plugin) = agentflow::plugin(name) {
            return Some(plugin);
        }
    }
    if let Some(plugin) = subagent::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = team::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = web::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = hmr::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = client_hmr::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = plugin_manager::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = plugin_inventory::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = action_cards::plugin(name) {
        return Some(plugin);
    }
    // Held: recommendations::plugin (dsh-plugin-recommendations,
    // dsh-creation-recommendations) needs pluginManager/actionCards/subagents/
    // profileContext in the profile; chaining it dropped the recorded skills
    // from the SDK profile (replay 5/48 -> 1/48). CapturedSkills keeps them.
    if let Some(plugin) = permissions::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = spill::plugin(name) {
        return Some(plugin);
    }
    // dsh-storage, dsh-storage-json, dsh-storage-domain (the `storage` hub,
    // the `json` backend and `storageDomain`, which dsh-schedule opens its
    // domain through).
    if let Some(plugin) = storage::plugin(name) {
        return Some(plugin);
    }
    // dsh-schedule (the `schedule` service; the desktop shell serves its own
    // and provides it into its root) and dsh-tool-schedule.
    if let Some(plugin) = schedule::plugin(name) {
        return Some(plugin);
    }
    // dsh-tool-ask-user, dsh-tool-cordis and the inspection registry of
    // dsh-cordis-host-runner (`cordisInspect` only; no dynamicCordisRunner).
    if let Some(plugin) = ask_cordis::plugin(name) {
        return Some(plugin);
    }
    // dsh-file-reference-local is served since the spine's Agents::list and
    // section_with answered ask 40. The skill
    // packages (dsh-skill, -filesystem, dsh-tool-skill) stay on core.rs,
    // interim and CapturedSkills until ask 38 (skill::plugin is not chained).
    if matches!(
        name,
        "@deepseek-ai/dsh-time-context"
            | "@deepseek-ai/dsh-agent-instructions"
            | "@deepseek-ai/dsh-file-reference-local"
    ) {
        if let Some(plugin) = context::plugin(name) {
            return Some(plugin);
        }
    }
    if let Some(plugin) = terminal_sessions::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = shell::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = leaves2::plugin(name) {
        return Some(plugin);
    }
    // PTC and workflows (core-ptc): dsh-ptc-runtime-node, dsh-workflow-ptc,
    // dsh-tool-workflow (replaces its captured entry) and the loud
    // dsh-tool-registry-ptc refusal.
    if let Some(plugin) = ptc::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = interim::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = credentials::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = mcp::plugin(name) {
        return Some(plugin);
    }
    if recorded {
        captured::plugin(name)
    } else {
        None
    }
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
    if let Some(now) = crate::sdk_cli::js_host::date_now() {
        return now as i64;
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// A random UUID v4 string.
pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
