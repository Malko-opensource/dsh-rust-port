//! Native services that commands and local plugins call: the command
//! registry (`@deepseek-ai/dsh-commands`, with `/feedback` from
//! `@deepseek-ai/dsh-command-feedback`), session feedback, and message
//! feedback (`@deepseek-ai/dsh-message-feedback`).
use super::agent::{Session, Shared};
use super::js_host::ServiceCall;
use super::session_log::{new_id, now_ms};
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub(crate) struct Commands {
    token: String,
    seq: AtomicU64,
}

impl Commands {
    pub fn new() -> Self {
        Self {
            token: new_id()[..8].to_owned(),
            seq: AtomicU64::new(0),
        }
    }
    fn mint(&self) -> String {
        format!(
            "cmd-{}-{}",
            self.token,
            self.seq.fetch_add(1, Ordering::SeqCst) + 1
        )
    }
}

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
fn anonymous_user_id(shared: &Shared) -> String {
    let file = shared.profile.home.join(".anonymous-user-id");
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

fn record_feedback(session: &mut Session, text: Option<&str>, category: Option<&str>) {
    let mut data = Map::new();
    if let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) {
        data.insert("text".into(), text.into());
    }
    if let Some(category) = category {
        data.insert("category".into(), category.into());
    }
    session
        .log
        .append("feedback/record", Value::Object(data), None);
}

/// Execute one slash command; returns `{ commandId, result }`.
pub(crate) fn execute_command(
    session: &mut Session,
    shared: &Arc<Shared>,
    input: &str,
) -> Result<Value, String> {
    let body = input
        .trim_start()
        .strip_prefix('/')
        .ok_or("commands start with \"/\"")?;
    let (name, raw) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let raw = raw.trim();
    let profile = &shared.profile;
    if name != "feedback" || !profile.has("@deepseek-ai/dsh-command-feedback") {
        return Err(format!("unknown command \"/{name}\""));
    }
    let command_id = shared.commands.mint();
    // `/feedback` does not record its input.
    session.log.append(
        "command/run",
        json!({"commandId": command_id, "name": name, "source": {"kind": "user"}}),
        None,
    );
    let result = if raw.is_empty() {
        json!({"kind": "error", "text": "Feedback text is required. Usage: /feedback <text>"})
    } else {
        record_feedback(session, Some(raw), None);
        json!({
            "kind": "success",
            "text": format!("Feedback recorded for session {}\nAnonymous user: {}.", session.log.id, anonymous_user_id(shared)),
        })
    };
    let mut done = Map::new();
    done.insert("commandId".into(), command_id.clone().into());
    done.insert("kind".into(), result["kind"].clone());
    if let Some(text) = result.get("text") {
        done.insert("text".into(), text.clone());
    }
    session
        .log
        .append("command/done", Value::Object(done), None);
    Ok(json!({"commandId": command_id, "result": result}))
}

fn items(session: &Session) -> Vec<Value> {
    let mut items: Vec<Value> = Vec::new();
    for event in &session.log.events {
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

fn rejected(error: Value) -> Value {
    json!({"ok": false, "error": error})
}

fn message_put(session: &mut Session, shared: &Shared, request: &Value) -> Value {
    let max = shared
        .profile
        .config("@deepseek-ai/dsh-message-feedback", "maxNoteBytes")
        .and_then(Value::as_u64)
        .unwrap_or(u64::MAX);
    let note = request["note"].as_str();
    if let Some(note) = note {
        if note.trim().is_empty() {
            return rejected(json!({"code": "note-blank"}));
        }
        if note.len() as u64 > max {
            return rejected(
                json!({"code": "note-too-large", "maxBytes": max, "actualBytes": note.len()}),
            );
        }
    }
    let message_id = &request["messageId"];
    let known = session.log.events.iter().any(|event| {
        event["type"] == "assistant/message"
            && event["surfaceOp"] == "append"
            && event["data"]["message"]["id"] == *message_id
    });
    if !known {
        return rejected(
            json!({"code": "target-not-found", "sessionId": session.log.id, "messageId": message_id}),
        );
    }
    let existing = items(session)
        .into_iter()
        .find(|item| item["messageId"] == *message_id);
    let current = existing
        .as_ref()
        .map_or(Value::Null, |item| item["version"].clone());
    if request.get("ifVersion").unwrap_or(&Value::Null) != &current {
        return rejected(json!({"code": "version-conflict", "current": existing}));
    }
    let category = request["category"].as_str();
    if category.is_some_and(|c| !FEEDBACK_CATEGORIES.contains(&c)) {
        return rejected(json!({"code": "invalid-category"}));
    }
    if let Some(existing) = &existing {
        if existing["rating"] == request["rating"]
            && existing["note"].as_str() == note
            && existing["category"].as_str() == category
        {
            return json!({"ok": true, "value": existing});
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
    session.log.append(
        "feedback/message-put",
        json!({"sessionId": session.log.id, "item": item}),
        None,
    );
    json!({"ok": true, "value": item})
}

fn message_delete(session: &mut Session, request: &Value) -> Value {
    let message_id = &request["messageId"];
    if let Some(existing) = items(session)
        .into_iter()
        .find(|item| item["messageId"] == *message_id)
    {
        if request["ifVersion"] != existing["version"] {
            return rejected(json!({"code": "version-conflict", "current": existing}));
        }
        session.log.append(
            "feedback/message-delete",
            json!({"sessionId": session.log.id, "messageId": message_id}),
            None,
        );
    }
    json!({"ok": true, "value": {"absent": true}})
}

/// Answer one service call from a local plugin bound to `session`.
pub(crate) fn serve(
    session: &mut Session,
    shared: &Arc<Shared>,
    call: &ServiceCall,
) -> Result<Value, String> {
    let request = call.args.first().cloned().unwrap_or(Value::Null);
    let foreign = |request: &Value| {
        request["sessionId"]
            .as_str()
            .is_some_and(|id| id != session.log.id)
    };
    match (call.service.as_str(), call.method.as_str()) {
        ("commands", "execute") => {
            let input = call
                .args
                .get(1)
                .and_then(Value::as_str)
                .ok_or("commands.execute needs input text")?;
            execute_command(session, shared, input)
        }
        ("sessionFeedback", "record")
            if shared.profile.has("@deepseek-ai/dsh-command-feedback") =>
        {
            if foreign(&request) {
                return Ok(rejected(
                    json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
                ));
            }
            record_feedback(
                session,
                request["text"].as_str(),
                request["category"].as_str(),
            );
            Ok(json!({"ok": true, "value": {"recorded": true}}))
        }
        ("messageFeedback", method) if shared.profile.has("@deepseek-ai/dsh-message-feedback") => {
            if foreign(&request) {
                return Ok(rejected(
                    json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
                ));
            }
            match method {
                "put" => Ok(message_put(session, shared, &request)),
                "delete" => Ok(message_delete(session, &request)),
                "list" => Ok(json!({"ok": true, "value": {"items": items(session)}})),
                other => Err(format!("messageFeedback.{other} is not available")),
            }
        }
        (service, method) => Err(format!(
            "service {service}.{method} is not available in the Rust runtime"
        )),
    }
}
