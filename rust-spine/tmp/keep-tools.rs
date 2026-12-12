//! The `tools` service (packages/core/tools registry and execution pipeline):
//! definitions advertised to the model and the handlers that run them come
//! from the same registration.
use super::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// The model-facing declaration of one tool.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    /// JSON schema of the arguments.
    pub parameters: Value,
    pub defer_loading: bool,
}

impl ToolDefinition {
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "name": self.name,
            "description": self.description,
            "parameters": self.parameters,
        });
        if self.defer_loading {
            value["deferLoading"] = Value::Bool(true);
        }
        value
    }
}

/// One call of a registered tool.
pub struct ToolInvocation {
    pub agent: AgentRef,
    pub turn: u64,
    pub step: u64,
    pub call_id: String,
    pub name: String,
    pub arguments: Value,
    /// Sequence number of the `tool/call` event.
    pub call_seq: u64,
    pub signal: Signal,
}

/// `ToolErrorInfo`: the structured identity of a failure (`HarnessError`
/// name and code). Persisted on `tool/result` as `error`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolErrorInfo {
    pub name: String,
    pub code: String,
    /// Raw user-facing detail; kept off the model-facing content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `ToolFailure`: the canonical failure of a call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolFailure {
    /// The message without the `Error: ` envelope.
    pub message: String,
    pub info: Option<ToolErrorInfo>,
}

/// The settled result of one call (`ToolExecutionResult`). Build it with
/// `..ToolOutcome::default()` so later fields do not break callers.
#[derive(Clone, Debug, Default)]
pub struct ToolOutcome {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub meta: Option<Value>,
    /// The execution-local canonical value of a success (MCP
    /// `{content, structuredContent}`, raw resource JSON, ...). Never
    /// written into `tool/result`.
    pub value: Option<Value>,
    /// The failure of an error result: its message and identity. Only
    /// `error.info` is persisted (`tool/result` data `error`).
    pub error: Option<ToolFailure>,
}

impl ToolOutcome {
    /// An error result whose content is `text` as given, with no identity.
    pub fn error(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            content: vec![json!({"type": "text", "text": text})],
            is_error: true,
            error: Some(ToolFailure {
                message: text.strip_prefix("Error: ").unwrap_or(&text).to_owned(),
                info: None,
            }),
            ..Self::default()
        }
    }

    /// `toolErrorResult`: content `Error: <message>` and the failure with
    /// its optional identity.
    pub fn failure(message: impl Into<String>, info: Option<ToolErrorInfo>) -> Self {
        let message = message.into();
        Self {
            content: vec![json!({"type": "text", "text": format!("Error: {message}")})],
            is_error: true,
            error: Some(ToolFailure { message, info }),
            ..Self::default()
        }
    }

    /// A success with its model-facing content and canonical value.
    pub fn success(content: Vec<Value>, value: Value) -> Self {
        Self {
            content,
            value: Some(value),
            ..Self::default()
        }
    }
}

/// `TOOL_ABORTED_BEFORE_DISPATCH`.
pub const TOOL_ABORTED_BEFORE_DISPATCH: &str = "ABORTED_BEFORE_DISPATCH";

pub trait ToolHandler: Send + Sync {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome>;
}

struct Entry {
    id: u64,
    definition: ToolDefinition,
    handler: Option<Arc<dyn ToolHandler>>,
}

/// The registry. Registrations are withdrawn with their fiber.
#[derive(Default)]
pub struct Tools {
    entries: Mutex<Vec<Entry>>,
    next: Mutex<u64>,
    revision: Mutex<Option<watch::Sender<u64>>>,
}

impl Tools {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            revision: Mutex::new(Some(watch::channel(0).0)),
            ..Self::default()
        })
    }

    fn bump(&self) {
        if let Some(sender) = self.revision.lock().unwrap().as_ref() {
            sender.send_modify(|revision| *revision += 1);
        }
    }

    /// Observe registration changes.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision
            .lock()
            .unwrap()
            .as_ref()
            .expect("tools revision")
            .subscribe()
    }

    /// Register a tool owned by `ctx`'s fiber. A tool without a handler is
    /// advertised but answers every call with an error.
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        definition: ToolDefinition,
        handler: Option<Arc<dyn ToolHandler>>,
    ) -> Result<Effect, String> {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        {
            let mut entries = self.entries.lock().unwrap();
            if entries
                .iter()
                .any(|entry| entry.definition.name == definition.name)
            {
                return Err(format!(
                    "tool \"{}\" is already registered",
                    definition.name
                ));
            }
            entries.push(Entry {
                id,
                definition,
                handler,
            });
        }
        self.bump();
        let tools = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(tools) = tools.upgrade() {
                tools.entries.lock().unwrap().retain(|entry| entry.id != id);
                tools.bump();
            }
        })
    }

    /// Current definitions, by name.
    pub fn definitions(&self) -> Vec<ToolDefinition> {
        let mut out: Vec<ToolDefinition> = self
            .entries
            .lock()
            .unwrap()
            .iter()
            .map(|entry| entry.definition.clone())
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    fn handler(&self, name: &str) -> Option<Option<Arc<dyn ToolHandler>>> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .find(|entry| entry.definition.name == name)
            .map(|entry| entry.handler.clone())
    }

    /// Run the tool calls of one assistant message in order, recording each
    /// `tool/call` and its `tool/result`.
    pub async fn execute(
        &self,
        agent: &AgentRef,
        turn: u64,
        step: u64,
        calls: &[Value],
        signal: &Signal,
    ) -> Result<(), String> {
        for call in calls {
            let call_id = call["id"].as_str().unwrap_or_default().to_owned();
            let name = call["name"].as_str().unwrap_or_default().to_owned();
            let arguments = call.get("arguments").cloned().unwrap_or(Value::Null);
            let call_seq = agent.append(
                "tool/call",
                json!({"turn": turn, "step": step, "callId": call_id, "name": name, "arguments": arguments}),
                None,
                false,
            )?;
            let outcome = if *signal.borrow() {
                ToolOutcome::failure(
                    "tool call aborted before dispatch",
                    Some(ToolErrorInfo {
                        name: "AbortError".into(),
                        code: TOOL_ABORTED_BEFORE_DISPATCH.into(),
                        reason: None,
                    }),
                )
            } else {
                match self.handler(&name) {
                    None => ToolOutcome::failure(
                        format!("unknown tool \"{name}\""),
                        Some(ToolErrorInfo {
                            name: "ToolNotFoundError".into(),
                            code: "UNKNOWN_TOOL".into(),
                            reason: None,
                        }),
                    ),
                    Some(None) => ToolOutcome::error(format!(
                        "tool \"{name}\" has no native implementation in this runtime"
                    )),
                    Some(Some(handler)) => {
                        handler
                            .execute(ToolInvocation {
                                agent: agent.clone(),
                                turn,
                                step,
                                call_id: call_id.clone(),
                                name: name.clone(),
                                arguments,
                                call_seq,
                                signal: signal.clone(),
                            })
                            .await
                    }
                }
            };
            let message = json!({
                "role": "tool",
                "source": {"kind": "tool", "callId": call_id},
                "toolCallId": call_id,
                "content": outcome.content,
                "isError": outcome.is_error,
                "id": uuid::Uuid::new_v4().to_string(),
            });
            let mut data = json!({"turn": turn, "step": step, "message": message});
            if let Some(info) = outcome.error.as_ref().and_then(|error| error.info.as_ref()) {
                data["error"] = serde_json::to_value(info).map_err(|error| error.to_string())?;
            }
            if let Some(meta) = outcome.meta {
                data["meta"] = meta;
            }
            agent.append("tool/result", data, Some(vec![call_seq]), true)?;
        }
        Ok(())
    }
}

impl ServiceBridge for Tools {}
