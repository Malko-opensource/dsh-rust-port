//! Connection-owned resources and server instructions (server-context.ts).
use crate::plugin_host::registries::system_prompt::{PromptSection, SectionLifecycle, SystemPrompt, Text};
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
/// mount).
pub fn register_server_context(ctx: &Context, server: &str, connection: Arc<dyn ServerContext>) -> Result<(), String> {
    if let Some(resources) = ctx.get::<McpResources>("mcpResources") {
        resources.register(ctx, server, connection.resources())?;
    }
    if let Some(prompt) = ctx.get::<SystemPrompt>("systemPrompt") {
        let order = crate::plugins::core::section_order("MCP_SERVERS")?;
        let source = Arc::downgrade(&connection);
        // A connection without instructions yields empty text, so the
        // replacement notice also has to read correctly alone.
        let superseded = format!(
            "The earlier instructions supplied by MCP server {} no longer apply.",
            serde_json::to_string(server).map_err(|error| error.to_string())?
        );
        prompt.section_with(
            ctx,
            PromptSection {
                name: format!("mcp:{server}"),
                order,
                text: Text::Provided(Arc::new(move |_| {
                    source.upgrade().map(|connection| connection.instructions()).unwrap_or_default()
                })),
                interpolate: false,
            },
            SectionLifecycle { replacement: Some(superseded.clone()), retirement: Some(superseded), ..SectionLifecycle::default() },
        )?;
    }
    Ok(())
}
