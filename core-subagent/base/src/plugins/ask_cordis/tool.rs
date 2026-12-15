//! `@deepseek-ai/dsh-tool-cordis` (packages/extensions/tool-cordis, original
//! 841f76d): the read-only `cordis_inspect` tool over `cordisInspect`
//! (`name = 'tool-cordis'`, `inject = ['tools', 'cordisInspect']`). No
//! prompt section.
use super::inspect::{CordisInspectRegistry, InspectFailure, SERVICE};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools,
};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::schema::{checked_arguments, validate};
use serde_json::{json, Value};
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-cordis";
const NAME: &str = "tool-cordis";
const TOOL: &str = "cordis_inspect";

const DESCRIPTION: &str = "Inspect runtime APIs before writing or configuring plugins. Omit query to discover providers, methods, and input schemas; then query an exact entry from that directory. Read-only: cannot invoke business Service methods or modify the runtime. Client queries require a connected page.";

/// The projected parameters.
pub fn parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "platform": { "type": "string", "description": "Provider platform.", "enum": ["host", "client"] },
                    "provider": { "type": "string", "description": "Provider ID from the directory." },
                    "method": { "type": "string", "description": "Method name from the directory." },
                    "input": { "description": "Arguments matching the method's input schema." }
                },
                "required": ["platform", "provider", "method"]
            }
        }
    })
}

/// `output.schema` (`{ type: 'json' }` projects to the empty schema).
fn output() -> Value {
    json!({})
}

/// `presentInspectCall(args)`.
pub fn present_inspect_call(args: &Value) -> Value {
    let title = match args.get("query") {
        None => "List Cordis Inspect Providers".to_owned(),
        Some(query) => format!(
            "Query Cordis {} {}.{}",
            query["platform"].as_str().unwrap_or_default(),
            query["provider"].as_str().unwrap_or_default(),
            query["method"].as_str().unwrap_or_default()
        ),
    };
    json!({ "card": "generic", "kind": "read", "title": title })
}

fn failure(error: InspectFailure) -> ToolOutcome {
    let info = error.code.clone().map(|code| ToolErrorInfo { name: error.name.clone(), code, reason: None });
    ToolOutcome::failure(error.message, info)
}

pub struct InspectTool {
    parameters: Value,
    registry: Arc<CordisInspectRegistry>,
}

impl InspectTool {
    pub fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: TOOL.into(),
            description: DESCRIPTION.into(),
            parameters: self.parameters.clone(),
            defer_loading: false,
        }
    }

    fn valid(&self, args: &Value) -> bool {
        validate(&self.parameters, args, "").is_empty()
    }

    async fn run(self: Arc<Self>, call: ToolInvocation) -> ToolOutcome {
        let args = match checked_arguments(&self.parameters, &call.arguments) {
            Ok(args) => args,
            Err(failure) => {
                return ToolOutcome::failure(
                    failure.message,
                    failure.name.map(|name| ToolErrorInfo {
                        name: name.into(),
                        code: failure.code.unwrap_or_default(),
                        reason: None,
                    }),
                )
            }
        };
        let value = match args.get("query") {
            None => json!({ "providers": self.registry.list() }),
            Some(query) => {
                let platform = query["platform"].as_str().unwrap_or_default();
                let provider = query["provider"].as_str().unwrap_or_default();
                let method = query["method"].as_str().unwrap_or_default();
                let data = match self
                    .registry
                    .query(platform, provider, method, query.get("input").cloned(), call.agent.clone(), call.signal.clone())
                    .await
                {
                    Ok(data) => data,
                    Err(error) => return failure(error),
                };
                json!({ "platform": platform, "provider": provider, "method": method, "data": data })
            }
        };
        // `render`: `JSON.stringify(value, null, 2)`.
        let text = serde_json::to_string_pretty(&value).unwrap_or_default();
        ToolOutcome::success(vec![json!({ "type": "text", "text": text })], value)
    }
}

struct Handler(Arc<InspectTool>);

impl ToolHandler for Handler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(self.0.clone().run(call))
    }

    fn present_call(&self, args: &Value) -> Option<Value> {
        self.0.valid(args).then(|| present_inspect_call(args))
    }

    fn output_schema(&self) -> Option<Value> {
        Some(output())
    }

    fn is_concurrency_safe(&self, args: &Value) -> bool {
        // Provider methods are read-only; each Client query settles by its own id.
        self.0.valid(args)
    }
}

/// `@deepseek-ai/dsh-tool-cordis`.
pub struct ToolCordisPlugin;

impl Plugin for ToolCordisPlugin {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", SERVICE])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let registry = ctx.get::<CordisInspectRegistry>(SERVICE).ok_or("the cordisInspect service is unavailable")?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let tool = Arc::new(InspectTool { parameters: parameters(), registry });
        tools.register(ctx, tool.definition(), Some(Arc::new(Handler(tool.clone()))))?;
        Ok(())
    }
}
