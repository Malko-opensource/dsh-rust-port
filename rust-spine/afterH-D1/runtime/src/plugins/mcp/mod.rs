//! The MCP packages (packages/mcp/*): `mcp-client` (one server connection
//! and its tools), `mcp-resources` (resource tools over the connected
//! servers), `mcp-manager` (the server fleet), and the MCP SDK wire layer they run on ([`wire`]).
pub mod account;
pub mod args;
pub mod client;
pub mod manager;
pub mod resources;
pub mod wire;

use crate::plugin_host::Plugin;
use std::sync::Arc;

/// The MCP package runtimes by package name.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-mcp-client" => Some(Arc::new(client::McpClientPlugin)),
        "@deepseek-ai/dsh-mcp-resources" => Some(Arc::new(resources::McpResourcesPlugin)),
        "@deepseek-ai/dsh-mcp-manager" => Some(Arc::new(manager::McpManagerPlugin)),
        "@deepseek-ai/dsh-mcp-manager/server" => Some(Arc::new(manager::McpServerRowPlugin)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
