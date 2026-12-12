//! `mcp-resources` (packages/mcp/mcp-resources): the `mcpResources`
//! service that holds each configured server's resource provider, and the
//! three shared model-facing resource tools, registered while at least one
//! server is.
//!
//! Known difference (ask 24, agent-scoped tools): the registry has no scope
//! filter, so every provider lives in one global layer; `scope` stays in
//! the registration path for the switch.
use super::client::server_context::{ResourceProvider, ResourceRequest};
use super::client::status::{once, Disposer};
use super::client::tools::execution_signal;
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::{BoxFuture, Context, Inject, Plugin, ServiceBridge};
use crate::plugins::mcp::args::{checked_arguments, ToolFailure};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

#[derive(Default)]
struct Layer {
    servers: BTreeMap<String, (u64, Arc<dyn ResourceProvider>)>,
    tools: Vec<crate::plugin_host::Effect>,
}

/// `McpResourceRuntime`.
pub struct McpResources {
    ctx: Context,
    layer: Mutex<Layer>,
    next: Mutex<u64>,
    me: Weak<McpResources>,
}

struct Opaque;
impl ServiceBridge for Opaque {}

impl McpResources {
    /// The sorted names of the registered servers.
    pub fn servers(&self) -> Vec<String> {
        self.layer.lock().unwrap().servers.keys().cloned().collect()
    }

    /// `register(server, provider)`: owned by `ctx`'s fiber.
    pub fn register(&self, ctx: &Context, server: &str, provider: Arc<dyn ResourceProvider>) -> Result<Disposer, String> {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        let first = {
            let mut layer = self.layer.lock().unwrap();
            if layer.servers.contains_key(server) {
                return Err(format!("MCP resource server \"{server}\" is already registered in this scope"));
            }
            layer.servers.insert(server.to_owned(), (id, provider));
            layer.servers.len() == 1
        };
        if first {
            match self.register_tools() {
                Ok(effects) => self.layer.lock().unwrap().tools = effects,
                Err(error) => {
                    self.layer.lock().unwrap().servers.remove(server);
                    return Err(error);
                }
            }
        }
        let me = self.me.clone();
        let name = server.to_owned();
        let remove = once(move || {
            let Some(runtime) = me.upgrade() else { return };
            let effects = {
                let mut layer = runtime.layer.lock().unwrap();
                if layer.servers.get(&name).is_some_and(|(existing, _)| *existing == id) {
                    layer.servers.remove(&name);
                }
                if layer.servers.is_empty() {
                    std::mem::take(&mut layer.tools)
                } else {
                    Vec::new()
                }
            };
            for effect in effects {
                effect.dispose();
            }
        });
        let effect_remove = remove.clone();
        let effect = ctx.effect(move || effect_remove())?;
        Ok(once(move || {
            remove();
            effect.dispose();
        }))
    }

    fn register_tools(&self) -> Result<Vec<crate::plugin_host::Effect>, String> {
        let tools = self.ctx.get::<Tools>("tools").ok_or("tools service is not available")?;
        let list = json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "Configured MCP server name."},
                "cursor": {"type": "string", "description": "Continuation cursor returned by this server."},
            },
            "required": ["server"],
        });
        let read = json!({
            "type": "object",
            "properties": {
                "server": {"type": "string", "description": "Configured MCP server name."},
                "uri": {"type": "string", "description": "Resource URI to read."},
            },
            "required": ["server", "uri"],
        });
        let entries = [
            ("list_mcp_resources", "List resources available from an MCP server.", list.clone(), Kind::List),
            (
                "list_mcp_resource_templates",
                "List parameterized resource URI templates from an MCP server.",
                list,
                Kind::Templates,
            ),
            (
                "read_mcp_resource",
                "Read an MCP resource by URI from the named server. Use a listed URI or an expanded resource template.",
                read,
                Kind::Read,
            ),
        ];
        let mut effects = Vec::new();
        for (name, description, parameters, kind) in entries {
            let handler = Arc::new(ResourceTool {
                runtime: self.me.clone(),
                parameters: parameters.clone(),
                kind,
            });
            match tools.register(
                &self.ctx,
                ToolDefinition {
                    name: name.into(),
                    description: description.into(),
                    parameters,
                    defer_loading: false,
                },
                Some(handler),
            ) {
                Ok(effect) => effects.push(effect),
                Err(error) => {
                    for effect in effects {
                        effect.dispose();
                    }
                    return Err(error);
                }
            }
        }
        Ok(effects)
    }

    fn provider(&self, server: &str) -> Option<Arc<dyn ResourceProvider>> {
        self.layer.lock().unwrap().servers.get(server).map(|(_, provider)| provider.clone())
    }

    /// The `mcp-resource-servers` section text.
    pub fn section_text(&self) -> String {
        let names = self.servers();
        if names.is_empty() {
            return String::new();
        }
        format!(
            "## MCP resource servers\n\nUse list_mcp_resources, list_mcp_resource_templates, or read_mcp_resource with one of these names as the server argument: {}.",
            crate::plugins::mcp::wire::js_json::stringify(&json!(names))
        )
    }
}

#[derive(Clone, Copy)]
enum Kind {
    List,
    Templates,
    Read,
}

struct ResourceTool {
    runtime: Weak<McpResources>,
    parameters: Value,
    kind: Kind,
}

/// `renderResourceResult(server, value)`.
pub fn render_resource_result(server: &str, value: &Value) -> String {
    fn replace(value: &Value) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, item)| {
                        let item = match item {
                            Value::String(blob) if key == "blob" => Value::String(format!(
                                "[binary resource: {} base64 characters; available to programmatic callers]",
                                blob.encode_utf16().count()
                            )),
                            other => replace(other),
                        };
                        (key.clone(), item)
                    })
                    .collect(),
            ),
            Value::Array(items) => Value::Array(items.iter().map(replace).collect()),
            other => other.clone(),
        }
    }
    format!("MCP server: {server}\n{}", crate::plugins::mcp::wire::js_json::stringify(&replace(value)))
}

impl ToolHandler for ResourceTool {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let runtime = self.runtime.clone();
        let parameters = self.parameters.clone();
        let kind = self.kind;
        let signal = execution_signal(&call);
        let arguments = call.arguments.clone();
        Box::pin(async move {
            let args = match checked_arguments(&parameters, &arguments) {
                Ok(args) => args,
                Err(failure) => return failure.outcome(),
            };
            let server = args["server"].as_str().unwrap_or_default().to_owned();
            let cursor = args.get("cursor").and_then(Value::as_str).map(str::to_owned);
            let request = match kind {
                Kind::List => ResourceRequest::List { cursor },
                Kind::Templates => ResourceRequest::Templates { cursor },
                Kind::Read => ResourceRequest::Read {
                    uri: args["uri"].as_str().unwrap_or_default().to_owned(),
                },
            };
            let Some(provider) = runtime.upgrade().and_then(|runtime| runtime.provider(&server)) else {
                return ToolFailure::arg(format!(
                    "server: MCP resource server \"{server}\" is unavailable in this agent's scope"
                ))
                .outcome();
            };
            let outcome = crate::plugins::mcp::wire::runtime::run(provider.request(request, signal)).await;
            match outcome {
                Ok(value) => ToolOutcome {
                    content: vec![json!({"type": "text", "text": render_resource_result(&server, &value)})],
                    is_error: false,
                    meta: None,
                },
                Err(error) => ToolOutcome::error(format!("Error: {}", error.message)),
            }
        })
    }
}

/// The `mcp-resources` plugin.
pub struct McpResourcesPlugin;

impl Plugin for McpResourcesPlugin {
    fn name(&self) -> &str {
        "mcp-resources"
    }

    fn inject(&self) -> Inject {
        Inject::required(&["tools"])
    }

    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let runtime = Arc::new_cyclic(|me| McpResources {
            ctx: ctx.clone(),
            layer: Mutex::default(),
            next: Mutex::new(0),
            me: me.clone(),
        });
        ctx.provide("mcpResources", runtime.clone(), Some(Arc::new(Opaque)))?;
        if let Some(prompt) = ctx.get::<SystemPrompt>("systemPrompt") {
            let order = crate::plugins::core::section_order("MCP_SERVERS")?;
            let source = Arc::downgrade(&runtime);
            prompt.section(
                ctx,
                PromptSection {
                    name: "mcp-resource-servers".into(),
                    order,
                    text: Text::Provided(Arc::new(move |_| {
                        source.upgrade().map(|runtime| runtime.section_text()).unwrap_or_default()
                    })),
                    interpolate: false,
                },
            )?;
        }
        Ok(())
    }
}
