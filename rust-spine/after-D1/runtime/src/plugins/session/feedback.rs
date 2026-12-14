//! `@deepseek-ai/dsh-command-feedback` (the `feedback/record` event, the
//! `sessionFeedback` Remote and `/feedback`) and
//! `@deepseek-ai/dsh-message-feedback` (the `messageFeedback` Remote: one
//! rating per assistant message, versioned, over live and stored Sessions).
//!
//! Design note (original 841f76d → Rust):
//! - `sessions.get(id)` is the live agent of that id (`agents` service).
//! - A stored Session is opened through `sessionPersistence`, read, appended
//!   to, and closed; a committed stored mutation is offered to
//!   `feedback/committed` observers.
//! - The original re-reads a live Session's flushed prefix from persistence
//!   after each mutation to prove durability; this host's live writer
//!   publishes appends itself (`BufferedSessionEvents`), so that check has no
//!   separate step here.
//! - A malformed stored `feedback/message-*` event fails the operation, as the
//!   original's `zod` parse does, with this module's own message.
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult, Commands};
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use crate::plugins::{new_id, now_ms};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub const COMMAND_PACKAGE: &str = "@deepseek-ai/dsh-command-feedback";
pub const MESSAGE_PACKAGE: &str = "@deepseek-ai/dsh-message-feedback";

/// `FEEDBACK_CATEGORIES`, in presentation order.
pub const FEEDBACK_CATEGORIES: [&str; 7] = [
    "task-result",
    "instruction-following",
    "product-interaction",
    "service-stability",
    "resource-cost",
    "security-privacy-permission",
    "other",
];

/// JavaScript `String.prototype.trim`.
fn js_trim(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(crate::js_text::trim(&units))
}

/// `/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i`.
fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
            group.len() == length && group.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/// `getOrCreateAnonymousUserId`: `$DSH_HOME/.anonymous-user-id`, minted on
/// first use and memoized per file for the process.
pub fn anonymous_user_id(ctx: &Context) -> String {
    static MEMO: OnceLock<Mutex<HashMap<std::path::PathBuf, String>>> = OnceLock::new();
    let file = ctx.facts().home.join(".anonymous-user-id");
    let memo = MEMO.get_or_init(Mutex::default);
    if let Some(id) = memo.lock().unwrap().get(&file) {
        return id.clone();
    }
    let read = |file: &std::path::Path| {
        std::fs::read_to_string(file)
            .ok()
            .map(|text| js_trim(&text))
            .filter(|value| is_uuid(value))
    };
    let id = read(&file).unwrap_or_else(|| {
        let created = new_id();
        let exclusive = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                use std::io::Write;
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&file)
                    .and_then(|mut handle| handle.write_all(format!("{created}\n").as_bytes()))
            });
        match exclusive {
            Ok(()) => created,
            Err(_) => read(&file).unwrap_or_else(|| {
                let _ = std::fs::write(&file, format!("{created}\n"));
                created
            }),
        }
    });
    memo.lock().unwrap().insert(file, id.clone());
    id
}

/// `recordFeedback`: trimmed text (absent when blank) and the category.
pub fn record_feedback(
    agent: &dyn AgentHandle,
    text: Option<&str>,
    category: Option<&Value>,
) -> Result<(), String> {
    let mut data = Map::new();
    let text = text.map(js_trim).unwrap_or_default();
    if !text.is_empty() {
        data.insert("text".into(), text.into());
    }
    if let Some(category) = category {
        data.insert("category".into(), category.clone());
    }
    agent
        .append("feedback/record", Value::Object(data), None, false)
        .map(drop)
}

fn live(ctx: &Context, id: &str) -> Option<Arc<Agent>> {
    ctx.get::<Agents>("agents")?.get(id)
}

fn rejected(error: Value) -> Value {
    json!({"ok": false, "error": error})
}

fn success(value: Value) -> Value {
    json!({"ok": true, "value": value})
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
            if method != "record" {
                return Err(format!("sessionFeedback.{method}() is not available"));
            }
            let request = args.into_iter().next().unwrap_or(Value::Null);
            let id = request["sessionId"].as_str().unwrap_or_default();
            let Some(agent) = live(&ctx, id) else {
                return Ok(rejected(
                    json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
                ));
            };
            record_feedback(
                agent.as_ref(),
                request["text"].as_str(),
                request.get("category"),
            )?;
            Ok(success(json!({"recorded": true})))
        })
    }
}

fn command_feedback(ctx: &Context, _config: Value) -> Result<(), String> {
    ctx.provide(
        "sessionFeedback",
        Arc::new(()),
        Some(Arc::new(SessionFeedback(ctx.clone()))),
    )?;
    let commands = ctx
        .get::<Commands>("commands")
        .ok_or("the commands service is unavailable")?;
    let home = ctx.clone();
    commands.register_with_input(
        ctx,
        CommandDefinition {
            definition_id: Some(COMMAND_PACKAGE.into()),
            name: "feedback".into(),
            description: "Record feedback about this session".into(),
            accepts_attachments: false,
            record_input: false,
            handler: Arc::new(move |invocation| {
                let home = home.clone();
                Box::pin(async move {
                    if js_trim(&invocation.raw_input).is_empty() {
                        return Ok(CommandResult::Error {
                            text: "Feedback text is required. Usage: /feedback <text>".into(),
                        });
                    }
                    record_feedback(invocation.agent.as_ref(), Some(&invocation.raw_input), None)?;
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
        "<text>",
    )?;
    Ok(())
}

/// `feedback/committed` (parallel): a stored Session's feedback mutation was
/// flushed; the inspection carries `meta` (header), `inheritedEventCount`
/// and the committed `events`.
pub struct FeedbackCommitted;
impl Event for FeedbackCommitted {
    const NAME: &'static str = "feedback/committed";
    type Listener = dyn Fn(Arc<Value>) -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

fn malformed(kind: &str) -> String {
    format!("message-feedback: malformed {kind} event")
}

/// `itemSchema`.
fn valid_item(item: &Value) -> bool {
    let timestamp = |value: &Value| {
        value
            .as_f64()
            .is_some_and(|n| n.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&n))
    };
    let non_empty = |value: &Value| value.as_str().is_some_and(|text| !text.is_empty());
    non_empty(&item["messageId"])
        && (item["rating"] == "positive" || item["rating"] == "negative")
        && item
            .get("note")
            .is_none_or(|note| note.as_str().is_some_and(|note| !js_trim(note).is_empty()))
        && item.get("category").is_none_or(|category| {
            category
                .as_str()
                .is_some_and(|c| FEEDBACK_CATEGORIES.contains(&c))
        })
        && item["version"].as_str().is_some_and(is_uuid)
        && timestamp(&item["createdAt"])
        && timestamp(&item["updatedAt"])
        && item["updatedAt"].as_f64() >= item["createdAt"].as_f64()
}

/// `currentItems`: the live items of `session_id`, in first-put order.
fn current_items(session_id: &str, events: &[Value]) -> Result<Vec<Value>, String> {
    let mut items: Vec<(String, Value)> = Vec::new();
    for event in events {
        let data = &event["data"];
        let session_ok = data["sessionId"].as_str().is_some_and(|id| !id.is_empty());
        match event["type"].as_str() {
            Some("feedback/message-put") => {
                if !session_ok || !valid_item(&data["item"]) {
                    return Err(malformed("feedback/message-put"));
                }
                if data["sessionId"] == session_id {
                    let id = data["item"]["messageId"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    match items.iter_mut().find(|(known, _)| *known == id) {
                        Some(slot) => slot.1 = data["item"].clone(),
                        None => items.push((id, data["item"].clone())),
                    }
                }
            }
            Some("feedback/message-delete") => {
                if !session_ok || !data["messageId"].as_str().is_some_and(|id| !id.is_empty()) {
                    return Err(malformed("feedback/message-delete"));
                }
                if data["sessionId"] == session_id {
                    items.retain(|(known, _)| data["messageId"] != known.as_str());
                }
            }
            _ => {}
        }
    }
    Ok(items.into_iter().map(|(_, item)| item).collect())
}

/// `deriveEventMessage(event)?.id` of an appended assistant message.
fn assistant_message_id(event: &Value) -> Option<&str> {
    let message = &event["data"]["message"];
    let non_empty = message["content"]
        .as_array()
        .is_some_and(|content| !content.is_empty());
    (event["type"] == "assistant/message" && event["surfaceOp"] == "append" && non_empty)
        .then(|| message["id"].as_str())
        .flatten()
}

/// `resolveNote`: an absent note, a visible note within `max_note_bytes` UTF-8 bytes, or the rejection.
fn resolve_note(max_note_bytes: f64, note: Option<&Value>) -> Result<Option<String>, Value> {
    let Some(note) = note.and_then(Value::as_str) else {
        return Ok(None);
    };
    if js_trim(note).is_empty() {
        return Err(rejected(json!({"code": "note-blank"})));
    }
    if note.len() as f64 > max_note_bytes {
        return Err(rejected(
            json!({"code": "note-too-large", "maxBytes": max_note_bytes as u64, "actualBytes": note.len()}),
        ));
    }
    Ok(Some(note.to_owned()))
}

/// Where a mutation goes: the live agent, or the opened stored Session.
enum Target {
    Live(Arc<Agent>),
    Stored(
        Arc<crate::sqlite_sessions::BufferedSessionEvents>,
        Arc<SessionPersistence>,
    ),
}

struct MessageFeedbackService {
    ctx: Context,
    max_note_bytes: f64,
    tails: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    admission: AtomicBool,
}

impl MessageFeedbackService {
    /// `resolveNote`.
    fn resolve_note(&self, note: Option<&Value>) -> Result<Option<String>, Value> {
        resolve_note(self.max_note_bytes, note)
    }

    fn open(&self, session_id: &str) -> Result<Option<Target>, String> {
        if let Some(agent) = live(&self.ctx, session_id) {
            return Ok(Some(Target::Live(agent)));
        }
        let persistence = self
            .ctx
            .get::<SessionPersistence>("sessionPersistence")
            .ok_or("the sessionPersistence service is unavailable")?;
        if persistence
            .store
            .header_for_id(&session_id.into())?
            .is_none()
        {
            return Ok(live(&self.ctx, session_id).map(Target::Live));
        }
        let session = persistence.open(session_id)?;
        Ok(Some(Target::Stored(session, persistence)))
    }

    fn events(target: &Target) -> Result<Vec<Value>, String> {
        let texts = match target {
            Target::Live(agent) => agent.session().logical_events()?,
            Target::Stored(session, _) => session.logical_events()?,
        };
        Ok(texts
            .iter()
            .filter_map(|text| serde_json::from_str::<Value>(text).ok())
            .filter(|event| event["type"] != "session")
            .collect())
    }

    /// Append (or only flush, for `None`) and close a stored Session.
    async fn finish(
        &self,
        target: Target,
        events: &[Value],
        mutation: Option<(&str, Value)>,
    ) -> Result<(), String> {
        match target {
            Target::Live(agent) => {
                if let Some((kind, data)) = mutation {
                    agent.append(kind, data, None, false)?;
                }
                Ok(())
            }
            Target::Stored(session, persistence) => {
                let mut committed = None;
                if let Some((kind, data)) = mutation {
                    let input = crate::sqlite_sessions::SessionEventInput {
                        event_type: kind.into(),
                        data: serde_json::value::to_raw_value(&data)
                            .map_err(|error| error.to_string())?,
                        source_event_seqs: None,
                        surface_op: None,
                    };
                    let appended = session.append(vec![input]);
                    if let Err(error) = appended {
                        let _ = persistence.dispose(&session).await;
                        return Err(error);
                    }
                    committed = Some(Self::events(&Target::Stored(
                        session.clone(),
                        persistence.clone(),
                    ))?);
                }
                persistence.dispose(&session).await?;
                if let Some(events) = committed {
                    let header = persistence.store.header_for_id(&session.id().clone())?;
                    let inspection = Arc::new(json!({
                        "meta": header.map(|h| serde_json::to_value(h).unwrap_or(Value::Null)),
                        "inheritedEventCount": 0,
                        "events": events,
                    }));
                    for listener in self.ctx.listeners::<FeedbackCommitted>() {
                        if let Err(error) = listener(inspection.clone()).await {
                            self.ctx.warn(format!(
                                "message-feedback: committed feedback observer failed {error}"
                            ));
                        }
                    }
                }
                let _ = events;
                Ok(())
            }
        }
    }

    async fn close(&self, target: Target) {
        if let Target::Stored(session, persistence) = target {
            let _ = persistence.dispose(&session).await;
        }
    }

    async fn list(&self, request: &Value) -> Result<Value, String> {
        let id = request["sessionId"].as_str().unwrap_or_default();
        let Some(target) = self.open(id)? else {
            return Ok(rejected(
                json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
            ));
        };
        let items = Self::events(&target).and_then(|events| current_items(id, &events));
        self.close(target).await;
        Ok(success(json!({"items": items?})))
    }

    async fn put(&self, request: &Value, note: Option<String>) -> Result<Value, String> {
        let id = request["sessionId"].as_str().unwrap_or_default();
        let Some(target) = self.open(id)? else {
            return Ok(rejected(
                json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
            ));
        };
        let events = match Self::events(&target) {
            Ok(events) => events,
            Err(error) => {
                self.close(target).await;
                return Err(error);
            }
        };
        let items = match current_items(id, &events) {
            Ok(items) => items,
            Err(error) => {
                self.close(target).await;
                return Err(error);
            }
        };
        let message_id = request["messageId"].as_str();
        if !events
            .iter()
            .any(|event| message_id.is_some() && assistant_message_id(event) == message_id)
        {
            self.close(target).await;
            return Ok(rejected(
                json!({"code": "target-not-found", "sessionId": request["sessionId"], "messageId": request["messageId"]}),
            ));
        }
        let existing = items
            .into_iter()
            .find(|item| item["messageId"] == request["messageId"]);
        let current = existing
            .as_ref()
            .map_or(Value::Null, |item| item["version"].clone());
        if request.get("ifVersion").unwrap_or(&Value::Null) != &current {
            self.close(target).await;
            return Ok(rejected(
                json!({"code": "version-conflict", "current": existing}),
            ));
        }
        if let Some(existing) = &existing {
            if existing["rating"] == request["rating"]
                && existing["note"].as_str() == note.as_deref()
                && existing.get("category") == request.get("category")
            {
                self.finish(target, &events, None).await?;
                return Ok(success(existing.clone()));
            }
        }
        let now = now_ms();
        let mut item = Map::new();
        item.insert("messageId".into(), request["messageId"].clone());
        item.insert("rating".into(), request["rating"].clone());
        if let Some(note) = &note {
            item.insert("note".into(), note.clone().into());
        }
        if let Some(category) = request.get("category") {
            item.insert("category".into(), category.clone());
        }
        item.insert("version".into(), new_id().into());
        let created = existing
            .as_ref()
            .map_or(json!(now), |e| e["createdAt"].clone());
        let updated = existing
            .as_ref()
            .and_then(|e| e["updatedAt"].as_i64())
            .map_or(now, |previous| previous.max(now));
        item.insert("createdAt".into(), created);
        item.insert("updatedAt".into(), updated.into());
        let item = Value::Object(item);
        self.finish(
            target,
            &events,
            Some((
                "feedback/message-put",
                json!({"sessionId": request["sessionId"], "item": item}),
            )),
        )
        .await?;
        Ok(success(item))
    }

    async fn delete(&self, request: &Value) -> Result<Value, String> {
        let id = request["sessionId"].as_str().unwrap_or_default();
        let Some(target) = self.open(id)? else {
            return Ok(rejected(
                json!({"code": "session-not-found", "sessionId": request["sessionId"]}),
            ));
        };
        let events = match Self::events(&target)
            .and_then(|events| current_items(id, &events).map(|items| (events, items)))
        {
            Ok(found) => found,
            Err(error) => {
                self.close(target).await;
                return Err(error);
            }
        };
        let (events, items) = events;
        match items
            .into_iter()
            .find(|item| item["messageId"] == request["messageId"])
        {
            Some(existing) => {
                if request.get("ifVersion").unwrap_or(&Value::Null) != &existing["version"] {
                    self.close(target).await;
                    return Ok(rejected(
                        json!({"code": "version-conflict", "current": existing}),
                    ));
                }
                self.finish(
                    target,
                    &events,
                    Some(("feedback/message-delete", json!({"sessionId": request["sessionId"], "messageId": request["messageId"]}))),
                )
                .await?;
            }
            None => self.finish(target, &events, None).await?,
        }
        Ok(success(json!({"absent": true})))
    }

    /// `enqueue`: operations on one Session run in call order.
    async fn enqueue(&self, request: Value, method: &str) -> Result<Value, String> {
        if !self.admission.load(Ordering::SeqCst) {
            return Err("message-feedback: service is disposing".into());
        }
        let id = request["sessionId"].as_str().unwrap_or_default().to_owned();
        // `put` validates its note before it is queued or touches persistence.
        let note = if method == "put" {
            match self.resolve_note(request.get("note")) {
                Ok(note) => note,
                Err(rejection) => return Ok(rejection),
            }
        } else {
            None
        };
        let queue = self.tails.lock().unwrap().entry(id).or_default().clone();
        let _turn = queue.lock().await;
        match method {
            "list" => self.list(&request).await,
            "put" => self.put(&request, note).await,
            _ => self.delete(&request).await,
        }
    }
}

struct MessageFeedbackBridge(Arc<MessageFeedbackService>);

impl ServiceBridge for MessageFeedbackBridge {
    fn call(
        &self,
        _caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.clone();
        Box::pin(async move {
            let request = args.into_iter().next().unwrap_or(Value::Null);
            match method.as_str() {
                "list" | "put" | "delete" => service.enqueue(request, &method).await,
                other => Err(format!("messageFeedback.{other}() is not available")),
            }
        })
    }
}

/// `Config.maxNoteBytes`: a required positive safe integer.
fn max_note_bytes(config: &Value) -> Result<f64, String> {
    config
        .get("maxNoteBytes")
        .and_then(Value::as_f64)
        .filter(|n| n.fract() == 0.0 && (1.0..=9_007_199_254_740_991.0).contains(n))
        .ok_or_else(|| "message-feedback: maxNoteBytes must be a positive safe integer".into())
}

fn message_feedback(ctx: &Context, config: Value) -> Result<(), String> {
    let max_note_bytes = max_note_bytes(&config)?;
    let service = Arc::new(MessageFeedbackService {
        ctx: ctx.clone(),
        max_note_bytes,
        tails: Mutex::default(),
        admission: AtomicBool::new(true),
    });
    ctx.provide(
        "messageFeedback",
        service.clone(),
        Some(Arc::new(MessageFeedbackBridge(service.clone()))),
    )?;
    ctx.effect(move || service.admission.store(false, Ordering::SeqCst))?;
    Ok(())
}

pub(super) fn command_plugin() -> Arc<dyn Plugin> {
    Arc::new(crate::plugins::FnPlugin {
        name: COMMAND_PACKAGE,
        inject: &["commands", "agents"],
        apply: command_feedback,
    })
}

pub(super) fn message_plugin() -> Arc<dyn Plugin> {
    Arc::new(crate::plugins::FnPlugin {
        name: MESSAGE_PACKAGE,
        inject: &["sessionPersistence", "agents"],
        apply: message_feedback,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// command-feedback.spec.ts: "publishes the fixed category taxonomy in presentation order".
    #[test]
    fn category_taxonomy_order() {
        assert_eq!(
            FEEDBACK_CATEGORIES,
            [
                "task-result",
                "instruction-following",
                "product-interaction",
                "service-stability",
                "resource-cost",
                "security-privacy-permission",
                "other"
            ]
        );
    }

    /// command-feedback.spec.ts: "normalizes surrounding whitespace without parsing command-like content".
    #[test]
    fn trims_like_javascript() {
        assert_eq!(
            js_trim(" /plan felt SLOW\n\ttwice today "),
            "/plan felt SLOW\n\ttwice today"
        );
        assert_eq!(js_trim("\u{feff}\u{a0} x \u{2028}"), "x");
        assert!(js_trim("   \n\t ").is_empty());
    }

    /// message-feedback.spec.ts: "reports non-blank and complete UTF-8 byte limits" and "rejects invalid configuration".
    #[test]
    fn note_limits_in_utf8_bytes() {
        assert_eq!(
            resolve_note(4.0, Some(&json!(" \n\t "))),
            Err(json!({"ok": false, "error": {"code": "note-blank"}}))
        );
        assert_eq!(
            resolve_note(4.0, Some(&json!("ééé"))),
            Err(
                json!({"ok": false, "error": {"code": "note-too-large", "maxBytes": 4, "actualBytes": 6}})
            )
        );
        assert_eq!(resolve_note(4.0, Some(&json!("😀"))), Ok(Some("😀".into())));
        assert_eq!(resolve_note(4.0, None), Ok(None));
        for config in [
            json!({"maxNoteBytes": 0}),
            json!({"maxNoteBytes": 1.5}),
            json!({}),
            json!({"maxNoteBytes": 9_007_199_254_740_992.0}),
        ] {
            assert_eq!(
                max_note_bytes(&config).unwrap_err(),
                "message-feedback: maxNoteBytes must be a positive safe integer"
            );
        }
    }

    fn item(message: &str, version: &str) -> Value {
        json!({"messageId": message, "rating": "positive", "version": version, "createdAt": 1, "updatedAt": 2})
    }

    const V1: &str = "6f1d3c1e-0000-4000-8000-000000000001";
    const V2: &str = "6f1d3c1e-0000-4000-8000-000000000002";

    /// The canonical fold: last put wins in first-put order, deletes remove, other Sessions' events are ignored.
    #[test]
    fn folds_current_items() {
        let put = |session: &str, item: Value| json!({"type": "feedback/message-put", "data": {"sessionId": session, "item": item}});
        let events = [
            put("s", item("a", V1)),
            put("s", item("b", V1)),
            put("other", item("c", V1)),
            put("s", item("a", V2)),
            json!({"type": "feedback/message-delete", "data": {"sessionId": "s", "messageId": "b"}}),
        ];
        assert_eq!(current_items("s", &events), Ok(vec![item("a", V2)]));
        let mut bad = item("a", V1);
        bad["category"] = json!("not-a-category");
        assert_eq!(
            current_items("s", &[put("s", bad)]).unwrap_err(),
            "message-feedback: malformed feedback/message-put event"
        );
        let mut late = item("a", V1);
        late["updatedAt"] = json!(0);
        assert!(current_items("s", &[put("s", late)]).is_err());
        assert!(current_items("s", &[put("s", item("a", "not-a-uuid"))]).is_err());
    }

    /// message-feedback.spec.ts: "accepts only non-empty assistant projections as targets".
    #[test]
    fn targets_only_non_empty_assistant_messages() {
        let assistant = |content: Value| json!({"type": "assistant/message", "surfaceOp": "append", "data": {"message": {"id": "m", "content": content}}});
        assert_eq!(
            assistant_message_id(&assistant(json!([{"type": "text", "text": "hi"}]))),
            Some("m")
        );
        assert_eq!(assistant_message_id(&assistant(json!([]))), None);
        assert_eq!(
            assistant_message_id(
                &json!({"type": "user/message", "surfaceOp": "append", "data": {"id": "m", "content": []}})
            ),
            None
        );
    }
}
