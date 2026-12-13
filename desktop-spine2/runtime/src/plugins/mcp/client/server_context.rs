//! Connection-owned resources and server instructions (server-context.ts).
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::mcp::resources::McpResources;
use crate::plugins::mcp::wire::error::ErrorValue;
use crate::plugins::mcp::wire::signal::AbortSignal;
use serde_json::Value;
use std::sync::Arc;

/// One resource request (`McpResourceRequest`).
#[derive(Clone, Debug, PartialEq)]
pub enum ResourceRequest {
    List { cursor: Option<String> },
    Templates { cursor: Option<String> },
    Read { uri: String },
}

impl ResourceRequest {
    pub fn method(&self) -> &'static str {
        match self {
            ResourceRequest::List { .. } => "resources/list",
            ResourceRequest::Templates { .. } => "resources/templates/list",
            ResourceRequest::Read { .. } => "resources/read",
        }
    }
}

/// `McpResourceProvider`: resource access through one server's live connection.
pub trait ResourceProvider: Send + Sync {
    fn request(&self, request: ResourceRequest, signal: AbortSignal) -> BoxFuture<'static, Result<Value, ErrorValue>>;
}

/// `ServerContext`.
pub trait ServerContext: Send + Sync {
    fn resources(&self) -> Arc<dyn ResourceProvider>;
    /// The last successfully connected server's attributed instructions.
    fn instructions(&self) -> String;
}

/// `registerServerContext(ctx, server, connection)`.
///
/// Known difference: the services must already be mounted when the
/// instance starts (the original's `ctx.inject` also waits for a later
/// mount), and the section's replacement/retirement notices have no slot in
/// the port's prompt registry.
pub fn register_server_context(ctx: &Context, server: &str, connection: Arc<dyn ServerContext>) -> Result<(), String> {
    if let Some(resources) = ctx.get::<McpResources>("mcpResources") {
        resources.register(ctx, server, connection.resources())?;
    }
    if let Some(prompt) = ctx.get::<SystemPrompt>("systemPrompt") {
        let order = crate::plugins::core::section_order("MCP_SERVERS")?;
        let source = Arc::downgrade(&connection);
        prompt.section(
            ctx,
            PromptSection {
                name: format!("mcp:{server}"),
                order,
                text: Text::Provided(Arc::new(move |_| {
                    source.upgrade().map(|connection| connection.instructions()).unwrap_or_default()
                })),
                interpolate: false,
            },
        )?;
    }
    Ok(())
}
