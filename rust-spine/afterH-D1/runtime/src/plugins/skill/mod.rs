//! The skill area (packages/skill/*):
//! - `@deepseek-ai/dsh-skill` → [`registry`] (the `skills` provider registry),
//! - `@deepseek-ai/dsh-skill-filesystem` → [`filesystem`],
//! - `@deepseek-ai/dsh-tool-skill` → [`tool`];
//! - bundled single-skill providers (the recommendation skills) → [`bundled`].
pub mod bundled;
pub mod filesystem;
pub mod registry;
pub mod tool;
pub mod watch;

use crate::plugin_host::fiber::Plugin;
use crate::plugins::FnPlugin;
use std::sync::Arc;

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let plugin = match name {
        "@deepseek-ai/dsh-skill" => FnPlugin {
            name: "@deepseek-ai/dsh-skill",
            inject: &[],
            apply: registry::apply,
        },
        "@deepseek-ai/dsh-skill-filesystem" => FnPlugin {
            name: "@deepseek-ai/dsh-skill-filesystem",
            inject: &["skills"],
            apply: filesystem::apply,
        },
        "@deepseek-ai/dsh-tool-skill" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-skill",
            inject: &["agents", "tools", "skills", "workingDirectory"],
            apply: tool::apply,
        },
        _ => return None,
    };
    Some(Arc::new(plugin))
}

#[cfg(test)]
mod tests;
