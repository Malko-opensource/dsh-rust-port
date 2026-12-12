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

/// The settled result of one call. Build it with `..ToolOutcome::default()`
/// so fields added later (ask 4: `value`, `error`) do not break callers.
#[derive(Clone, Debug, Default)]
pub struct ToolOutcome {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub meta: Option<Value>,
}

impl ToolOutcome {
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            content: vec![json!({"type": "text", "text": text.into()})],
            is_error: true,
            meta: None,
        }
    }
}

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
                ToolOutcome::error("Tool call was aborted")
            } else {
                match self.handler(&name) {
                    None => ToolOutcome::error(format!("Unknown tool: {name}")),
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
            if let Some(meta) = outcome.meta {
                data["meta"] = meta;
            }
            agent.append("tool/result", data, Some(vec![call_seq]), true)?;
        }
        Ok(())
    }
}

impl ServiceBridge for Tools {}
