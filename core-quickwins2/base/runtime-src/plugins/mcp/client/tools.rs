//! Tool bridge (tools.ts): list the server's tools, register them under
//! `mcp__<server>__<raw>` names, call them on the generation that listed
//! them, and project results to model content.
use super::diagnostic::{describe_error, mcp_request_error, session_refused};
use super::schema_check;
use super::status::{Disposer, StatusCell};
use super::tool_loading::ToolLoader;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::mcp::wire::client::{Client, RequestOptions};
use crate::plugins::mcp::wire::error::{ErrorKind, ErrorValue, Mark};
use crate::plugins::mcp::wire::signal::AbortSignal;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

const MAX_PUBLIC_NAME_LENGTH: usize = 64;
const HASH_LENGTH: usize = 12;

/// `publicToolName(serverName, rawName)`.
pub fn public_tool_name(server_name: &str, raw_name: &str) -> String {
    let joined = format!("mcp__{server_name}__{raw_name}");
    // `String.replace` over UTF-16 units: every non-matching unit becomes `_`.
    let normalized: String = joined
        .encode_utf16()
        .map(|unit| {
            let c = char::from_u32(unit as u32).filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-');
            c.unwrap_or('_')
        })
        .collect();
    if normalized == joined && normalized.len() <= MAX_PUBLIC_NAME_LENGTH {
        return normalized;
    }
    let mut hasher = Sha256::new();
    hasher.update(server_name.as_bytes());
    hasher.update([0u8]);
    hasher.update(raw_name.as_bytes());
    let hash: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    let keep = MAX_PUBLIC_NAME_LENGTH - HASH_LENGTH - 1;
    let head: String = normalized.chars().take(keep).collect();
    format!("{head}_{}", &hash[..HASH_LENGTH])
}

/// The attempts of one generation's tools, by raw name.
pub type Sends = Arc<HashMap<String, SendFn>>;

/// The replacement a refused call waits for: `None` while pending, then
/// the replacement's attempts or `None` when it does not connect.
pub type Replacement = watch::Receiver<Option<Option<Sends>>>;

/// A call's rejection: a failure, or the session refusal with its replacement.
#[derive(Clone)]
pub enum CallError {
    Failed(ErrorValue),
    Refused(ErrorValue, Replacement),
}

impl CallError {
    pub fn error(&self) -> &ErrorValue {
        match self {
            CallError::Failed(error) | CallError::Refused(error, _) => error,
        }
    }
}

/// One execution of a tool, as the bridge sees it.
#[derive(Clone)]
pub struct Execution {
    pub signal: AbortSignal,
}

/// `McpToolSend`.
pub type SendFn = Arc<dyn Fn(Map<String, Value>, Execution) -> BoxFuture<'static, Result<Value, CallError>> + Send + Sync>;

/// `McpCallRecovery`.
#[derive(Clone)]
pub struct Recovery {
    pub refusal: Arc<dyn Fn(&ErrorValue) -> Option<Replacement> + Send + Sync>,
    pub publish: Arc<dyn Fn(Sends) + Send + Sync>,
}

/// `ToolBridgeOptions`.
#[derive(Clone)]
pub struct BridgeOptions {
    pub server_name: String,
    pub tool_call_timeout_ms: f64,
    pub signal: AbortSignal,
    pub redact: Option<Arc<dyn Fn(&str) -> String + Send + Sync>>,
    pub loader: Option<Arc<ToolLoader>>,
    pub registrar: Arc<StatusCell>,
    pub recovery: Option<Recovery>,
}

/// The live registrations of one generation, by public name.
pub type Disposers = Vec<(String, Disposer)>;

/// One tool ready to register: its definition and handler.
#[derive(Clone)]
pub struct BuiltTool {
    pub definition: ToolDefinition,
    pub handler: Arc<dyn ToolHandler>,
}

fn abort_error() -> ErrorValue {
    ErrorValue::named("AbortError", "This operation was aborted", ErrorKind::Plain)
}

/// The execution signal of one registry invocation.
pub fn execution_signal(call: &ToolInvocation) -> AbortSignal {
    AbortSignal::from_watch(call.signal.clone(), abort_error())
}

/// `syncTools(client, ctx, opts, previous, eligible)`.
pub async fn sync_tools(
    client: &Client,
    ctx: &Context,
    opts: &BridgeOptions,
    previous: Disposers,
    eligible: impl Fn() -> bool,
) -> Result<Disposers, (ErrorValue, Disposers)> {
    let response = if client.server_capabilities().and_then(|caps| caps.get("tools").cloned()).is_none() {
        json!({"tools": []})
    } else {
        match client
            .list_tools(RequestOptions {
                timeout_ms: None,
                signal: Some(opts.signal.clone()),
            })
            .await
        {
            Ok(response) => response,
            Err(error) => return Err((error, previous)),
        }
    };
    let mut definitions: Vec<(String, String, BuiltTool)> = Vec::new();
    let mut sends: HashMap<String, SendFn> = HashMap::new();
    for tool in response["tools"].as_array().cloned().unwrap_or_default() {
        let raw = tool["name"].as_str().unwrap_or_default().to_owned();
        let public = public_tool_name(&opts.server_name, &raw);
        if definitions.iter().any(|(name, _, _)| *name == public) {
            return Err((
                ErrorValue::plain(format!(
                    "mcp-client({}): server listed tool \"{raw}\" more than once — invalid tool list",
                    opts.server_name
                )),
                previous,
            ));
        }
        if opts.loader.as_ref().is_some_and(|loader| loader.name == public) {
            ctx.warn(format!(
                "mcp-client({}): server tool \"{raw}\" is not offered because its name is the on-demand loader's",
                opts.server_name
            ));
            continue;
        }
        let output_check = tool.get("outputSchema").map(|schema| schema_check::compile(schema));
        let send = make_send(client.clone(), opts.clone(), raw.clone(), output_check.map(|check| check.map(Arc::new)));
        sends.insert(raw.clone(), send.clone());
        let task_required = tool["execution"]["taskSupport"] == "required";
        let handler: Arc<dyn ToolHandler> = Arc::new(McpToolHandler {
            raw_name: raw.clone(),
            task_required,
            call: Arc::new({
                let send = send.clone();
                let raw = raw.clone();
                let timeout = opts.tool_call_timeout_ms;
                move |args, execution| {
                    let send = send.clone();
                    let raw = raw.clone();
                    Box::pin(async move {
                        match send(args.clone(), execution.clone()).await {
                            Ok(value) => Ok(value),
                            Err(CallError::Refused(error, replacement)) => {
                                send_again(&raw, error, replacement, args, execution, timeout).await
                            }
                            Err(CallError::Failed(error)) => Err(error),
                        }
                    })
                }
            }),
        });
        let definition = ToolDefinition {
            name: public.clone(),
            description: tool["description"].as_str().unwrap_or_default().to_owned(),
            parameters: tool.get("inputSchema").cloned().unwrap_or_else(|| json!({})),
            defer_loading: false,
        };
        definitions.push((public, raw, BuiltTool { definition, handler }));
    }
    if !eligible() {
        return Ok(previous);
    }
    // Registration is host state: it runs on the host thread (thread
    // policy) while this task, on the MCP thread, awaits it.
    let registrar = opts.registrar.clone();
    let loader = opts.loader.clone();
    let host_ctx = ctx.clone();
    let registration = opts
        .registrar
        .on_host(move || {
            for (_, dispose) in previous {
                dispose();
            }
            let mut disposers: Disposers = Vec::new();
            let registered = match &loader {
                None => {
                    let mut outcome = Ok(());
                    for (public, _, built) in &definitions {
                        match registrar.register(&host_ctx, built.definition.clone(), built.handler.clone()) {
                            Ok(dispose) => disposers.push((public.clone(), dispose)),
                            Err(error) => {
                                outcome = Err(error);
                                break;
                            }
                        }
                    }
                    outcome
                }
                Some(loader) => {
                    let offered: Vec<(String, BuiltTool)> =
                        definitions.iter().map(|(_, raw, built)| (raw.clone(), built.clone())).collect();
                    loader.publish(offered).map(|dispose| disposers.push((loader.name.clone(), dispose)))
                }
            };
            if registered.is_err() {
                for (_, dispose) in disposers.drain(..) {
                    dispose();
                }
            }
            (registered, disposers)
        })
        .await;
    let disposers = match registration {
        Ok((Ok(()), disposers)) => disposers,
        Ok((Err(error), _)) | Err(error) => {
            ctx.warn(format!(
                "mcp-client({}): tool registration failed, no tools registered: Error: {error}",
                opts.server_name
            ));
            let failure = ErrorValue::local("MCP tool registration failed", "MCP_TOOL_REGISTRATION_FAILED")
                .with_mark(Mark::Registration)
                .with_cause(ErrorValue::plain(error));
            return Err((failure, Vec::new()));
        }
    };
    // A disposer may run on the MCP thread (a lost connection clears its
    // tools there): its host work is posted to the host thread.
    // The host route outlives the cell, so a disposer that runs after the
    // cell is gone still reaches the host thread.
    let cell = Arc::downgrade(&opts.registrar);
    let route = opts.registrar.route();
    let disposers = disposers
        .into_iter()
        .map(|(name, dispose)| {
            let (cell, route) = (cell.clone(), route.clone());
            let on_host: Disposer = Arc::new(move || {
                let dispose = dispose.clone();
                match cell.upgrade() {
                    Some(cell) => cell.post_host(move || dispose()),
                    None => route.post(move || dispose()),
                }
            });
            (name, on_host)
        })
        .collect::<Disposers>();
    if let Some(recovery) = &opts.recovery {
        (recovery.publish)(Arc::new(sends));
    }
    Ok(disposers)
}

fn make_send(
    client: Client,
    opts: BridgeOptions,
    raw: String,
    output_check: Option<Result<Arc<schema_check::Compiled>, String>>,
) -> SendFn {
    Arc::new(move |args: Map<String, Value>, execution: Execution| {
        let client = client.clone();
        let opts = opts.clone();
        let raw = raw.clone();
        let output_check = output_check.clone();
        Box::pin(async move {
            let invalid = |reason: String| {
                let message = format!("Tool \"{raw}\" returned an invalid MCP result: {reason}");
                let message = match &opts.redact {
                    Some(redact) => redact(&message),
                    None => message,
                };
                CallError::Failed(ErrorValue::tool(message, "MCP_INVALID_RESULT"))
            };
            if opts.signal.aborted() {
                return Err(CallError::Failed(ErrorValue::tool(
                    format!("mcp-client({}): server is disconnected", opts.server_name),
                    "MCP_SERVER_UNAVAILABLE",
                )));
            }
            if let Some(Err(compile_error)) = &output_check {
                return Err(invalid(format!("its output schema cannot be compiled: {compile_error}")));
            }
            let signal = AbortSignal::any(&[execution.signal.clone(), opts.signal.clone()]);
            let result = client
                .call_tool(
                    &raw,
                    Value::Object(args),
                    RequestOptions {
                        timeout_ms: Some(opts.tool_call_timeout_ms.max(0.0) as u64),
                        signal: Some(signal),
                    },
                )
                .await;
            let result = match result {
                Ok(result) => result,
                Err(error) => {
                    if let Some(reason) = execution.signal.reason() {
                        return Err(CallError::Failed(reason));
                    }
                    if let Some(reason) = opts.signal.reason() {
                        return Err(CallError::Failed(reason));
                    }
                    if let Some(replacement) = opts.recovery.as_ref().and_then(|recovery| (recovery.refusal)(&error)) {
                        return Err(CallError::Refused(session_refused(), replacement));
                    }
                    let redact = opts.redact.clone();
                    let redactor = redact.as_ref().map(|redact| redact.as_ref() as &dyn Fn(&str) -> String);
                    return Err(CallError::Failed(mcp_request_error(&error, &format!("tool \"{raw}\""), redactor)));
                }
            };
            if result.get("isError") != Some(&Value::Bool(true)) {
                if let Some(Ok(check)) = &output_check {
                    let failure = match result.get("structuredContent") {
                        None => Some("the tool has an output schema but returned no structured content".to_owned()),
                        Some(structured) => check
                            .check(structured)
                            .map(|message| format!("structured content does not match the output schema: {message}")),
                    };
                    if let Some(failure) = failure {
                        return Err(invalid(failure));
                    }
                }
                return Ok(result);
            }
            match &opts.redact {
                None => Ok(result),
                Some(redact) => {
                    let content = result["content"].as_array().cloned().unwrap_or_default();
                    Ok(json!({"isError": true, "content": [{"type": "text", "text": redact(&extract_text(&content, &raw))}]}))
                }
            }
        })
    })
}

/// `sendAgain`: send a refused call once more on the replacement connection.
async fn send_again(
    raw: &str,
    refused: ErrorValue,
    mut replacement: Replacement,
    args: Map<String, Value>,
    execution: Execution,
    timeout_ms: f64,
) -> Result<Value, ErrorValue> {
    execution.signal.throw_if_aborted()?;
    let waited = tokio::select! {
        outcome = replacement.wait_for(|value| value.is_some()) => outcome.ok().and_then(|value| value.clone()).flatten(),
        _ = execution.signal.wait() => None,
        _ = tokio::time::sleep(Duration::from_millis(timeout_ms.max(0.0) as u64)) => None,
    };
    execution.signal.throw_if_aborted()?;
    let Some(send) = waited.and_then(|sends| sends.get(raw).cloned()) else {
        return Err(refused);
    };
    send(args, execution).await.map_err(|error| error.error().clone())
}

/// The raw-result callback of one bridged tool.
pub type CallFn = Arc<dyn Fn(Map<String, Value>, Execution) -> BoxFuture<'static, Result<Value, ErrorValue>> + Send + Sync>;

/// `createMcpToolDefinition`'s executor and projection.
pub struct McpToolHandler {
    pub raw_name: String,
    pub task_required: bool,
    pub call: CallFn,
}

impl McpToolHandler {
    /// The canonical result and its model content, or the failure.
    pub async fn run(&self, arguments: Value, execution: Execution) -> Result<(Value, Vec<Value>), ErrorValue> {
        if self.task_required {
            return Err(ErrorValue::tool(
                format!(
                    "Tool \"{}\" requires task-based execution, which this bridge does not support",
                    self.raw_name
                ),
                "MCP_UNSUPPORTED_TASK_EXECUTION",
            ));
        }
        let args = match crate::plugins::mcp::args::parse_arguments(&arguments) {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        let result = (self.call)(args, execution.clone()).await?;
        if let Some(issues) = call_tool_result_issues(&result) {
            return Err(ErrorValue::tool(
                format!("Tool \"{}\" returned an invalid MCP result: {issues}", self.raw_name),
                "MCP_INVALID_RESULT",
            ));
        }
        let content = result["content"].as_array().cloned().unwrap_or_default();
        let text = extract_text(&content, &self.raw_name);
        if result.get("isError") == Some(&Value::Bool(true)) {
            return Err(ErrorValue::tool(text, "MCP_TOOL_ERROR"));
        }
        let mut value = json!({"content": content});
        if let Some(structured) = result.get("structuredContent") {
            value["structuredContent"] = structured.clone();
        }
        let projected = if content.iter().any(|block| block.get("type") == Some(&json!("image"))) {
            project_images(&content, &self.raw_name)
        } else {
            vec![json!({"type": "text", "text": text})]
        };
        Ok((value, projected))
    }
}

impl ToolHandler for McpToolHandler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let raw_name = self.raw_name.clone();
        let task_required = self.task_required;
        let handler_call = self.call.clone();
        let signal = execution_signal(&call);
        let arguments = call.arguments.clone();
        Box::pin(async move {
            let handler = McpToolHandler {
                raw_name,
                task_required,
                call: handler_call,
            };
            let outcome = crate::plugins::mcp::wire::runtime::run(async move {
                handler.run(arguments, Execution { signal }).await
            })
            .await;
            match outcome {
                // The canonical MCP value for programmatic callers, the
                // projected content for the model.
                Ok((value, content)) => ToolOutcome::success(content, value),
                Err(error) => ToolOutcome::failure(error_message(&error), error_info(&error)),
            }
        })
    }
}

/// `errorInfo(error)`: the `{ name, code }` of a `HarnessError`
/// (`McpToolError`, `McpLocalError`), none for any other error.
pub fn error_info(error: &ErrorValue) -> Option<crate::plugin_host::registries::tools::ToolErrorInfo> {
    error.harness_code().map(|code| crate::plugin_host::registries::tools::ToolErrorInfo {
        name: error.name.clone(),
        code: code.to_owned(),
        reason: None,
    })
}

/// `toolErrorMessage(error)`.
pub fn error_message(error: &ErrorValue) -> String {
    error.message.clone()
}

/// The `CallToolResult` shape check of the bridge (always passes for a
/// result the SDK already validated).
fn call_tool_result_issues(result: &Value) -> Option<String> {
    let Some(object) = result.as_object() else {
        return Some("Invalid input: expected object".into());
    };
    match object.get("content") {
        Some(Value::Array(_)) | None => {}
        Some(_) => return Some("Invalid input: expected array".into()),
    }
    // `structuredContent` is any JSON value here (specTypeSchemas'
    // CallToolResult, recorded with Node: 5, "x", [1] and null pass).
    if let Some(flag) = object.get("isError") {
        if !flag.is_boolean() {
            return Some("Invalid input: expected boolean".into());
        }
    }
    None
}

fn image_diagnostic(block: &Value, reason: &str) -> String {
    let media = block.get("mimeType").and_then(Value::as_str).unwrap_or("unknown media type");
    format!("[image unavailable: {media}; {reason}; raw image data remains available to programmatic callers]")
}

const IMAGE_MEDIA_TYPES: &[&str] = &["image/png", "image/jpeg", "image/webp", "image/gif"];

fn decode_image(block: &Value) -> Result<(), String> {
    let media = block.get("mimeType").and_then(Value::as_str).unwrap_or_default();
    if !IMAGE_MEDIA_TYPES.contains(&media) {
        return Err("the declared media type is not PNG, JPEG, WebP, or GIF".into());
    }
    let data = block.get("data").and_then(Value::as_str).unwrap_or_default();
    use base64::Engine;
    let canonical = data.len() % 4 == 0
        && data.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
        && base64::engine::general_purpose::STANDARD
            .decode(data)
            .is_ok_and(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes) == data);
    if !canonical {
        return Err("the image data is not canonical base64".into());
    }
    Ok(())
}

/// `prepareImageProjection` without an attachment store: invalid images
/// report their own reason, valid ones that no store is mounted.
fn project_images(content: &[Value], tool: &str) -> Vec<Value> {
    let mut errors: HashMap<usize, String> = HashMap::new();
    for (index, block) in content.iter().enumerate() {
        if block.is_object() && block.get("type") == Some(&json!("image")) {
            if let Err(reason) = decode_image(block) {
                errors.insert(index, reason);
            }
        }
    }
    if !errors.is_empty() {
        return project_content(content, tool, &|block, index| {
            json!({"type": "text", "text": image_diagnostic(block, errors.get(&index).map(String::as_str).unwrap_or("another image in the same result was invalid"))})
        });
    }
    project_content(content, tool, &|block, _| {
        json!({"type": "text", "text": image_diagnostic(block, "no attachment store is mounted")})
    })
}

/// `extractText(content, toolName)`.
pub fn extract_text(content: &[Value], tool: &str) -> String {
    project_content(content, tool, &|block, _| {
        json!({"type": "text", "text": image_diagnostic(block, "this result was not admitted to durable model context")})
    })
    .iter()
    .map(|block| block["text"].as_str().unwrap_or_default().to_owned())
    .collect::<Vec<_>>()
    .join("\n")
}

/// `projectContent(content, toolName, image)`.
pub fn project_content(content: &[Value], tool: &str, image: &dyn Fn(&Value, usize) -> Value) -> Vec<Value> {
    let mut projected = Vec::new();
    let mut text: Vec<String> = Vec::new();
    let flush = |projected: &mut Vec<Value>, text: &mut Vec<String>| {
        if !text.is_empty() {
            projected.push(json!({"type": "text", "text": text.join("\n")}));
            text.clear();
        }
    };
    for (index, value) in content.iter().enumerate() {
        let Some(block) = value.as_object() else {
            text.push("[unsupported MCP content block: expected an object]".into());
            continue;
        };
        let kind = block.get("type").map(js_string).unwrap_or_else(|| "undefined".into());
        let field = |name: &str| block.get(name).filter(|value| !value.is_null()).map(js_string);
        match kind.as_str() {
            "text" => {
                if let Some(value) = block.get("text") {
                    text.push(js_string(value));
                }
            }
            "image" => {
                flush(&mut projected, &mut text);
                projected.push(image(value, index));
            }
            "resource_link" => match (field("name"), field("uri")) {
                (Some(name), Some(uri)) => text.push(format!("Resource link: {name} ({uri})")),
                _ => text.push("[resource link unavailable: the MCP block is missing its name or URI]".into()),
            },
            "audio" => text.push(format!(
                "[audio result unsupported: {}; raw audio data remains available to programmatic callers]",
                field("mimeType").unwrap_or_else(|| "unknown media type".into())
            )),
            "resource" => {
                text.push("[embedded resource unsupported; raw resource data remains available to programmatic callers]".into())
            }
            other => text.push(format!("[unsupported MCP content type: {other}]")),
        }
    }
    flush(&mut projected, &mut text);
    if projected.is_empty() {
        return vec![json!({"type": "text", "text": format!("({tool} returned no model-visible content)")})];
    }
    projected
}

fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "null".into(),
        Value::Object(_) => "[object Object]".into(),
        other => crate::plugins::mcp::wire::js_json::stringify(other),
    }
}

/// `describeError` re-export for callers formatting bridge failures.
pub fn describe(error: &ErrorValue) -> String {
    describe_error(error)
}
