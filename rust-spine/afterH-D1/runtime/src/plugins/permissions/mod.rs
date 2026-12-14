//! Permissions: native ports of `dsh-sandbox` (the seam's policy and service
//! vocabulary), `dsh-sandbox-policy`, `dsh-user-approval` and
//! `dsh-permission-presets` (original 841f76d, packages/sandbox/sandbox,
//! packages/sandbox/sandbox-policy, packages/interaction/user-approval,
//! packages/interaction/permission-presets).
//!
//! # Service API for enforcing tools (shell, filesystem)
//!
//! The services are read by name, as the original's `ctx.<name>`:
//!
//! - `ctx.get::<SandboxPolicyService>("sandboxPolicy")`
//!   - `default_mode: SandboxMode` — the deployment default (a confining
//!     executor advertises it as its `sandboxMode`).
//!   - `resolve(Some(&agent), None) -> Result<SandboxExecutionPolicy, SandboxError>`
//!     — the standing policy of one call: session override (last
//!     `sandbox/mode`) over the default, the session's working directory as
//!     `workspace_root`, configured and registered extra roots, `session_id`.
//!     `resolve(None, None)` is the agentless policy. Pass `Some(mode)` to
//!     stamp an approved escalation onto the same root.
//!     An unreadable session log fails the call (never the default).
//!   - `override_of(&agent) -> Result<Option<SandboxMode>, String>`
//!     (`Ok(None)`: no override; `Err`: unreadable log),
//!     `register_writable_root(&caller_ctx, &agent, dir)`.
//! - `ctx.get::<ApprovalService>("approval")`
//!   - `request(ApprovalRequest { agent, tool_name, call_id, reason,
//!     display_reason, signal }).await -> Result<ApprovalOutcome, String>` —
//!     needs an open turn; logs `approval/asked` + `approval/decided`; the
//!     `never` policy rejects before any answerer; no answerer, a failing
//!     answerer or a panic is `Unavailable`; an aborted signal `Cancelled`.
//!     Once `approval/asked` commits, the decision and `approval/decided`
//!     complete on their own task even if the caller drops the future.
//!   - `set_policy(&agent, policy)`, `override_of(&agent) ->
//!     Result<Option<ApprovalPolicy>, String>`,
//!     `effective_policy(&agent)`, `policy` (the configured default).
//! - Escalation ([`sandbox`]): a tool validates its `sandbox_permissions` +
//!   `justification` with [`sandbox::validate_escalation_args`], resolves the
//!   standing policy, then calls [`sandbox::approve_escalation`] with
//!   `EscalationRequest { requested_mode, justification, effective_mode:
//!   policy.mode, subject: "command" }` and `EscalationApproval { approver:
//!   ctx.get("approval"), agent, call_id, tool_name: "bash", signal }`. It
//!   returns the granted mode for this one call, or an
//!   [`sandbox::EscalationFailure`]: `Refused(SandboxError { name, code,
//!   message })` (nothing executed), `Aborted` (keep the call's own
//!   cancellation) or `Approval(error)`. Execute under
//!   `resolve(Some(&agent), Some(granted))`.
//! - Model-facing texts: [`sandbox::sandbox_denial_marker`],
//!   [`sandbox::escalation_hint_marker`],
//!   [`sandbox::sandbox_permissions_description`],
//!   [`sandbox::ESCALATION_TARGETS`] (the schema enum).
//! - Providers: a `sandbox` provider registers a [`sandbox::SandboxHandle`]
//!   (`Arc<dyn SandboxProvider>`); `confine(argv, policy, signal)` returns
//!   [`sandbox::ConfinedArgv`] or a fail-closed [`sandbox::SandboxError`]
//!   (`SandboxError::unavailable`, `::preparation`). Root and diagnostic
//!   helpers: [`sandbox::writable_roots`], [`sandbox::workspace_writable_roots`],
//!   [`sandbox::canonical_path`], [`sandbox::classify_runner_failure`],
//!   [`sandbox::matches_signature`], [`sandbox::is_runner_spawn_failure`]
//!   (pass a [`sandbox::SpawnFailure`] built with `SpawnFailure::of_spawn`
//!   at the spawn site: without its syscall/path facts nothing is
//!   attributed to the runner).
//! - Answerers (an SDK or UI bridge) register the `approval/request`
//!   waterfall: `ctx.on::<ApprovalRequestEvent>(listener)`; call `next()` to
//!   delegate. [`user_approval::ApprovalOutcome::normalize`] maps an
//!   untrusted wire answer.
//! - Presets: `ctx.get::<PermissionPresetService>("permissionPresets")` —
//!   `resolve(name)`, `set(&agent, name)`, `current(&agent)`, `catalog()`,
//!   `set_preset(session_id, preset)` (the `set` Remote), `register_auto`.
//!   It reads the confining executor's default from the `shell` service's
//!   bridge projection: `ServiceBridge::project()` must return an object
//!   whose `"sandboxMode"` is the mode string (absent for an unconfined
//!   executor), as the original reads `ctx.shell.sandboxMode`.
//!
//! # Differences from the original host
//!
//! - There is no `sessionProjections` registry: the `sandboxMode`,
//!   `approvalState` and `permissions` units are folds over the live
//!   Session's committed log ([`session_log`]), so they are not published
//!   as wire projections (no `permissions` projection key or change feed).
//! - `approval/request` dispatch is agent-scoped as the original's
//!   `scopeTarget(req.agent, req.agent)`: `listeners_for(agent id)` reaches
//!   that agent's scoped answerers and every unscoped one.
//! - The `catalog`/`set` Remotes are Rust methods and bridge calls, with no
//!   Typert gateway; `defaultPreset` is read from configuration (no
//!   settings service).
//! - Pending host API: `agent/created` on resume (pinning a restored agent
//!   rides on it). The mount-time pinning pass uses `Agents::list()`
//!   ([`session_log::live_agents`]); the `sandbox:policy` prompt is a
//!   fallible provider.
//! - The Session's directory is the host `workingDirectory` service's,
//!   read through `registries::working_directory(ctx)`. The interim
//!   provider reports only the opening directory, so Host moves
//!   (`workspace-root/change`) move the boundary only once the session
//!   plugin provides the service.
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

pub mod permission_presets;
pub mod sandbox;
pub mod sandbox_local;
pub mod sandbox_policy;
mod session_log;
#[cfg(test)]
mod tests;
pub mod user_approval;
pub mod user_questions;
pub mod windows_acl;

pub use permission_presets::PermissionPresetService;
pub use sandbox::{SandboxExecutionPolicy, SandboxMode};
pub use sandbox_policy::SandboxPolicyService;
pub use user_approval::{
    ApprovalOutcome, ApprovalPolicy, ApprovalRequest, ApprovalRequestEvent, ApprovalService,
};

pub(crate) use sandbox::js_trim;

/// The plugin of a ported package.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        sandbox_policy::PACKAGE => Some(sandbox_policy::plugin()),
        user_approval::PACKAGE => Some(user_approval::plugin()),
        permission_presets::PACKAGE => Some(permission_presets::plugin()),
        sandbox_local::PACKAGE => Some(sandbox_local::plugin()),
        user_questions::PACKAGE => Some(user_questions::plugin()),
        _ => None,
    }
}

/// Node's `path.isAbsolute` for this platform.
fn is_absolute(path: &str) -> bool {
    is_absolute_for(path, cfg!(windows))
}

/// `path.win32.isAbsolute` / `path.posix.isAbsolute`.
pub(crate) fn is_absolute_for(path: &str, windows: bool) -> bool {
    if windows {
        let bytes = path.as_bytes();
        bytes.first().is_some_and(|b| *b == b'/' || *b == b'\\')
            || (bytes.len() > 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && (bytes[2] == b'/' || bytes[2] == b'\\'))
    } else {
        path.starts_with('/')
    }
}

/// Whether a path is usable as an execution-world grant: absolute, no NUL.
pub(crate) fn is_execution_world_path(path: &str) -> bool {
    is_absolute(path) && !path.contains('\0')
}

/// `path.win32.resolve` / `path.posix.resolve` of an absolute path. On
/// win32 the root is kept whole: a drive (`C:\`), a UNC share
/// (`\\server\share\`, which `..` never climbs out of), or a bare `\`.
pub(crate) fn lexical_resolve_for(path: &str, windows: bool) -> String {
    if !windows {
        let parts = resolve_segments(path.split('/'));
        return format!("/{}", parts.join("/"));
    }
    let normalized = path.replace('/', "\\");
    let bytes = normalized.as_bytes();
    let (root, rest) = if normalized.starts_with("\\\\") {
        let mut segments = normalized[2..].splitn(3, '\\');
        match (segments.next(), segments.next()) {
            (Some(server), Some(share)) if !server.is_empty() && !share.is_empty() => (
                format!("\\\\{server}\\{share}\\"),
                segments.next().unwrap_or_default().to_owned(),
            ),
            _ => ("\\".to_owned(), normalized.clone()),
        }
    } else if bytes.len() > 1 && bytes[1] == b':' {
        (format!("{}\\", &normalized[..2]), normalized[2..].to_owned())
    } else {
        ("\\".to_owned(), normalized.clone())
    };
    format!("{root}{}", resolve_segments(rest.split('\\')).join("\\"))
}

fn resolve_segments<'a>(segments: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut parts: Vec<&str> = Vec::new();
    for part in segments {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts
}

/// The confining executor's default mode, read from the `shell` service's
/// bridge projection (`ctx.shell.sandboxMode`).
pub(crate) fn shell_sandbox_mode(ctx: &Context) -> Option<SandboxMode> {
    let view = ctx.bridge("shell")?.project()?;
    view.get("sandboxMode")?.as_str().and_then(SandboxMode::parse)
}

/// One bridge call from a JavaScript plugin.
pub(crate) struct JsCall<'a> {
    ctx: &'a Context,
    service: &'a str,
    method: &'a str,
}

impl<'a> JsCall<'a> {
    pub(crate) fn new(
        ctx: &'a Context,
        service: &'a str,
        method: &'a str,
        _args: &[Value],
    ) -> Self {
        Self {
            ctx,
            service,
            method,
        }
    }

    /// Resolve an agent argument (`{ id }`, `{ session: { id } }` or an id)
    /// to the live agent.
    pub(crate) fn agent(&self, value: Option<&Value>) -> Result<AgentRef, String> {
        let value = value.map(|value| {
            value
                .get("session")
                .filter(|session| session.is_object())
                .unwrap_or(value)
        });
        crate::plugins::agent_loop::agent_arg(self.ctx, value)
    }

    pub(crate) fn unavailable(&self) -> String {
        format!(
            "{}.{}() is not available to JavaScript plugins",
            self.service, self.method
        )
    }
}
