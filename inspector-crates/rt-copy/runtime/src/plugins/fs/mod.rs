//! The filesystem area: `@deepseek-ai/dsh-fs` (service vocabulary and
//! events), `dsh-fs-local`, `dsh-fs-observation-policy`, `dsh-tool-fs`,
//! `dsh-tool-fs-search` and `dsh-tool-str-replace-editor`. `dsh-fs-patch` is
//! the existing `crate::fs_patch` port. `dsh-fs-sandbox` is not ported here.
pub mod diff;
pub mod local;
pub mod observation;
mod patch;
pub mod paths;
pub mod read_render;
pub mod sandbox;
pub mod schema;
pub mod search;
pub mod service;
pub mod str_replace;
pub mod tool_fs;

use crate::plugin_host::fiber::Plugin;
use crate::plugins::FnPlugin;
use serde_json::Value;
use std::sync::Arc;

fn apply_fs_local(ctx: &crate::plugin_host::Context, config: Value) -> Result<(), String> {
    let config = local::LocalConfig::parse(&config)?;
    let fs = service::FsService(Arc::new(local::LocalFileSystem::new(config)));
    ctx.provide("fs", Arc::new(fs), Some(Arc::new(service::Opaque)))?;
    Ok(())
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let plugin = match name {
        "@deepseek-ai/dsh-fs-local" => FnPlugin {
            name: "@deepseek-ai/dsh-fs-local",
            inject: &[],
            apply: apply_fs_local,
        },
        "@deepseek-ai/dsh-fs-observation-policy" => FnPlugin {
            name: "@deepseek-ai/dsh-fs-observation-policy",
            inject: &[],
            apply: observation::apply,
        },
        "@deepseek-ai/dsh-tool-fs" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-fs",
            inject: &["tools", "fs", "systemPrompt", "workingDirectory"],
            apply: tool_fs::apply,
        },
        "@deepseek-ai/dsh-tool-fs-search" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-fs-search",
            inject: &["tools", "systemPrompt", "workingDirectory"],
            apply: search::apply,
        },
        "@deepseek-ai/dsh-tool-str-replace-editor" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-str-replace-editor",
            inject: &["tools", "fs"],
            apply: str_replace::apply,
        },
        _ => return None,
    };
    Some(Arc::new(plugin))
}

#[cfg(test)]
mod tests;
