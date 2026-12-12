//! The one adapter between the permission packages and the Session's
//! working directory: `ctx.get('workingDirectory')?.get(session) ??
//! session.header.cwd` (packages/sandbox/sandbox-policy).
//!
//! The directory belongs to the host's `workingDirectory` service
//! ([`WorkingDirectoryRead`](crate::plugin_host::registries::working_directory::WorkingDirectoryRead)):
//! it decides what a Host move changes and what a Session with no
//! recorded directory falls back to. Without the service, the header's
//! `cwd` is used, and a header with none resolves to `None` (the policy's
//! own `workspaceRoot`).
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::Context;

/// The Session's current directory, or `None` when neither the service
/// nor the header names one.
pub(crate) fn current(ctx: &Context, session: &dyn AgentHandle) -> Option<String> {
    match working_directory(ctx) {
        Some(service) => Some(service.get(session)),
        None => session.header()["cwd"].as_str().map(str::to_owned),
    }
}
