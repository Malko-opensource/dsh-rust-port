//! The context area (packages/context/*): request-time context plugins.
//!
//! - `@deepseek-ai/dsh-time-context` → [`time_context`].
//! - `@deepseek-ai/dsh-agent-instructions` → [`instructions`].
//! - `@deepseek-ai/dsh-file-reference{,-local}` → [`file_reference`].
pub mod file_reference;
pub mod instructions;
pub mod time_context;
pub mod windows_zones;

use crate::plugin_host::fiber::Plugin;
use crate::plugins::FnPlugin;
use std::sync::Arc;

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let plugin = match name {
        "@deepseek-ai/dsh-time-context" => FnPlugin {
            name: "@deepseek-ai/dsh-time-context",
            inject: &["agents", "sessionProjections"],
            apply: time_context::apply,
        },
        "@deepseek-ai/dsh-agent-instructions" => FnPlugin {
            name: "@deepseek-ai/dsh-agent-instructions",
            inject: &["agents", "workingDirectory"],
            apply: instructions::apply,
        },
        "@deepseek-ai/dsh-file-reference-local" => FnPlugin {
            name: "@deepseek-ai/dsh-file-reference-local",
            inject: &["agents", "workingDirectory"],
            apply: file_reference::apply_local,
        },
        _ => return None,
    };
    Some(Arc::new(plugin))
}

#[cfg(test)]
pub(crate) mod testkit;
#[cfg(test)]
mod tests;
