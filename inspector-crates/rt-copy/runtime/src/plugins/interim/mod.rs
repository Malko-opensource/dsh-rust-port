//! Interim ports: packages whose runtime is narrowed to the behavior the
//! recorded SDK scenarios observe so far. Each registers through the host
//! API like a full port and states what it leaves out.
//!
//! - `permissions`: `dsh-sandbox-policy`, `dsh-user-approval`,
//!   `dsh-permission-presets` — standing modes, their Session events and
//!   runtime contexts; no enforcement, answerers or `/permission` yet.
//! - `session`: `dsh-working-directory` (context and `get` only),
//!   `dsh-session-title` (deterministic fallback only),
//!   `dsh-session-log-deepseek` (`delivery-accepted` records only, no upload).
//! - `feedback`: `dsh-command-feedback`, `dsh-message-feedback`.
//! - `tool_bash`: foreground `bash` through `bash -c` with job records, and
//!   `dsh-jobs-local` as the `jobs` presence those records depend on. It
//!   bypasses the shell provider, sandbox and approvals (rework step 3).
//! - `tool_skill`: `dsh-tool-skill` (catalog message and `skill` tool) and
//!   `dsh-skill-filesystem` (SKILL.md front matter discovery).
mod feedback;
mod permissions;
mod session;
pub(crate) use session::WorkingDirectory;
mod tool_bash;
mod tool_skill;

use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::tools::ToolHandler;
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    permissions::plugin(name)
        .or_else(|| session::plugin(name))
        .or_else(|| feedback::plugin(name))
        .or_else(|| tool_skill::plugin(name))
        .or_else(|| tool_bash::plugin(name))
}

/// The interim handler of a captured tool, when one exists.
pub(super) fn tool_handler(
    package: &str,
    tool: &str,
    ctx: &Context,
    config: &Value,
) -> Option<Arc<dyn ToolHandler>> {
    match (package, tool) {
        ("@deepseek-ai/dsh-tool-bash", "bash") => Some(tool_bash::handler(ctx, config)),
        _ => None,
    }
}
