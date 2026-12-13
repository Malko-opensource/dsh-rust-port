//! `dsh-command-feedback` (`/feedback` and the `sessionFeedback` service) and
//! `dsh-message-feedback` (the `messageFeedback` service).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult, Commands};
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::{new_id, now_ms};
use serde_json::{json, Map, Value};
use std::sync::Arc;

const FEEDBACK_CATEGORIES: [&str; 7] = [
    "task-result",
    "instruction-following",
    "product-interaction",
    "service-stability",
    "resource-cost",
    "security-privacy-permission",
    "other",
];

/// `$DSH_HOME/.anonymous-user-id`, minted on first use.
fn anonymous_user_id(ctx: &Context) -> String {
    let file = ctx.facts().home.join(".anonymous-user-id");
    if let Ok(text) = std::fs::read_to_string(&file) {
        let value = text.trim();
        if uuid::Uuid::parse_str(value).is_ok() && value.len() == 36 {
            return value.to_owned();
        }
    }
    let id = new_id();
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&file, format!("{id}\n"));
    id
}

fn record(
    agent: &dyn AgentHandle,
    text: Option<&str>,
    category: Option<&str>,
) -> Result<(), String> {
    let mut data = Map::new();
    if let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) {
        data.insert("text".into(), text.into());
    }
    if let Some(category) = category {
        data.insert("category".into(), category.into());
    }
    agent
        .append("feedback/record", Value::Object(data), None, false)
        .map(drop)
}

fn rejected(error: Value) -> Value {
    json!({"ok": false, "error": error})
}

fn target(ctx: &Context, request: &Value) -> Result<Arc<Agent>, Value> {
    let id = request["sessionId"].as_str().unwrap_or_default();
    ctx.get::<Agents>("agents")
        .and_then(|agents| agents.get(id))
        .ok_or_else(|| {
            rejected(json!({"code": "session-not-found", "sessionId": request["sessionId"]}))
        })
}

struct SessionFeedback(Context);

impl ServiceBridge for SessionFeedback {
    fn call(
        &self,
        _caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let ctx = self.0.clone();
        Box::pin(async move {
            let request = args.first().cloned().unwrap_or(Value::Null);
            if method != "record" {
                return Err(format!("sessionFeedback.{method}() is not available"));
            }
            let agent = match target(&ctx, &request) {
                Ok(agent) => agent,
                Err(rejection) => return Ok(rejection),
            };
            record(
                agent.as_ref(),
                request["text"].as_str(),
                request["category"].as_str(),
            )?;
            Ok(json!({"ok": true, "value": {"recorded": true}}))
        })
    }
}

struct CommandFeedback;

impl Plugin for CommandFeedback {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-command-feedback"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["commands", "agents"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.provide(
            "sessionFeedback",
            Arc::new(()),
            Some(Arc::new(SessionFeedback(ctx.clone()))),
        )?;
        let commands = ctx
            .get::<Commands>("commands")
            .ok_or("the commands service is unavailable")?;
        let home = ctx.clone();
        commands.register(
            ctx,
            CommandDefinition {
                definition_id: None,
                name: "feedback".into(),
                description: "Send feedback about this session".into(),
                accepts_attachments: false,
                record_input: false,
                handler: Arc::new(move |invocation| {
                    let home = home.clone();
                    Box::pin(async move {
                        let text = invocation.raw_input.trim();
                        if text.is_empty() {
                            return Ok(CommandResult::Error {
                                text: "Feedback text is required. Usage: /feedback <text>".into(),
                            });
                        }
                        record(invocation.agent.as_ref(), Some(text), None)?;
                        Ok(CommandResult::Success {
                            text: Some(format!(
                                "Feedback recorded for session {}\nAnonymous user: {}.",
                                invocation.agent.id(),
                                anonymous_user_id(&home)
                            )),
                            source_event_seq: None,
                        })
                    })
                }),
            },
        )?;
        Ok(())
    }
}

fn events(agent: &Agent) -> Vec<Value> {
    agent
        .session()
        .logical_events()
        .unwrap_or_default()
        .iter()
        .filter_map(|text| serde_json::from_str(text).ok())
        .collect()
}

fn items(events: &[Value]) -> Vec<Value> {
    let mut items: Vec<Value> = Vec::new();
    for event in events {
        match event["type"].as_str() {
            Some("feedback/message-put") => {
                let item = event["data"]["item"].clone();
                items.retain(|known| known["messageId"] != item["messageId"]);
                items.push(item);
            }
            Some("feedback/message-delete") => {
                items.retain(|known| known["messageId"] != event["data"]["messageId"]);
            }
            _ => {}
        }
    }
    items
}

fn message_put(agent: &Agent, max: u64, request: &Value) -> Result<Value, String> {
    let note = request["note"].as_str();
    if let Some(note) = note {
        if note.trim().is_empty() {
            return Ok(rejected(json!({"code": "note-blank"})));
        }
        if note.len() as u64 > max {
            return Ok(rejected(
                json!({"code": "note-too-large", "maxBytes": max, "actualBytes": note.len()}),
            ));
        }
    }
    let events = events(agent);
    let message_id = &request["messageId"];
    let known = events.iter().any(|event| {
        event["type"] == "assistant/message"
            && event["surfaceOp"] == "append"
            && event["data"]["message"]["id"] == *message_id
    });
    if !known {
        return Ok(rejected(
            json!({"code": "target-not-found", "sessionId": agent.id(), "messageId": message_id}),
        ));
    }
    let existing = items(&events)
        .into_iter()
        .find(|item| item["messageId"] == *message_id);
    let current = existing
        .as_ref()
        .map_or(Value::Null, |item| item["version"].clone());
    if request.get("ifVersion").unwrap_or(&Value::Null) != &current {
        return Ok(rejected(
            json!({"code": "version-conflict", "current": existing}),
        ));
    }
    let category = request["category"].as_str();
    if category.is_some_and(|category| !FEEDBACK_CATEGORIES.contains(&category)) {
        return Ok(rejected(json!({"code": "invalid-category"})));
    }
    if let Some(existing) = &existing {
        if existing["rating"] == request["rating"]
            && existing["note"].as_str() == note
            && existing["category"].as_str() == category
        {
            return Ok(json!({"ok": true, "value": existing}));
        }
    }
    let now = now_ms();
    let mut item = Map::new();
    item.insert("messageId".into(), message_id.clone());
    item.insert("rating".into(), request["rating"].clone());
    if let Some(note) = note {
        item.insert("note".into(), note.into());
    }
    if let Some(category) = category {
        item.insert("category".into(), category.into());
    }
    item.insert("version".into(), new_id().into());
    let created = existing
        .as_ref()
        .and_then(|e| e["createdAt"].as_i64())
        .unwrap_or(now);
    let updated = existing
        .as_ref()
        .and_then(|e| e["updatedAt"].as_i64())
        .map_or(now, |u| u.max(now));
    item.insert("createdAt".into(), created.into());
    item.insert("updatedAt".into(), updated.into());
    let item = Value::Object(item);
    agent.append(
        "feedback/message-put",
        json!({"sessionId": agent.id(), "item": item}),
        None,
        false,
    )?;
    Ok(json!({"ok": true, "value": item}))
}

fn message_delete(agent: &Agent, request: &Value) -> Result<Value, String> {
    let message_id = &request["messageId"];
    if let Some(existing) = items(&events(agent))
        .into_iter()
        .find(|item| item["messageId"] == *message_id)
    {
        if request["ifVersion"] != existing["version"] {
            return Ok(rejected(
                json!({"code": "version-conflict", "current": existing}),
            ));
        }
        agent.append(
            "feedback/message-delete",
            json!({"sessionId": agent.id(), "messageId": message_id}),
            None,
            false,
        )?;
    }
    Ok(json!({"ok": true, "value": {"absent": true}}))
}

struct MessageFeedbackBridge {
    ctx: Context,
    max_note_bytes: u64,
}

impl ServiceBridge for MessageFeedbackBridge {
    fn call(
        &self,
        _caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let ctx = self.ctx.clone();
        let max = self.max_note_bytes;
        Box::pin(async move {
            let request = args.first().cloned().unwrap_or(Value::Null);
            let agent = match target(&ctx, &request) {
                Ok(agent) => agent,
                Err(rejection) => return Ok(rejection),
            };
            match method.as_str() {
                "put" => message_put(&agent, max, &request),
                "delete" => message_delete(&agent, &request),
                "list" => Ok(json!({"ok": true, "value": {"items": items(&events(&agent))}})),
                other => Err(format!("messageFeedback.{other}() is not available")),
            }
        })
    }
}

struct MessageFeedback;

impl Plugin for MessageFeedback {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-message-feedback"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let max_note_bytes = config
            .get("maxNoteBytes")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX);
        ctx.provide(
            "messageFeedback",
            Arc::new(()),
            Some(Arc::new(MessageFeedbackBridge {
                ctx: ctx.clone(),
                max_note_bytes,
            })),
        )?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-command-feedback" => Some(Arc::new(CommandFeedback)),
        "@deepseek-ai/dsh-message-feedback" => Some(Arc::new(MessageFeedback)),
        _ => None,
    }
}
