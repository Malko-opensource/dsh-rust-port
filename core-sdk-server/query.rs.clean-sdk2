//! `session/query` input routing and command completion
//! (packages/sdk/server/src/query-content.ts, query-input.ts,
//! query-activity.ts).
//!
//! Design note (original 841f76d → Rust):
//! - `AsyncLocalStorage` ownership of one native invocation → the
//!   [`INVOCATION`] task-local around `commands.execute`: events delivered
//!   inside the command's own task belong to it. Interim (spine ask 30):
//!   events are delivered by whichever task pumps the session, and work the
//!   command spawns loses the task-local, so ownership is approximate until
//!   the host carries the invocation through spawns and event delivery.
//! - The goal service's `goal/activation-changed` listener and
//!   `goalUnavailable` need the goal service, which this build does not
//!   compose; goal outcomes still come from durable `goal/change` events.
use super::{SdkServer, Transport};
use crate::plugin_host::registries::agents::{AgentDisposed, AgentError, AgentStatus, SessionEvent};
use crate::plugin_host::registries::commands::{CommandExecution, CommandResult};
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind};
use crate::plugin_host::Effect;
use crate::plugins::agent_loop::Agent;
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

tokio::task_local! {
    /// The query activity whose native invocation the current task runs.
    pub(crate) static INVOCATION: u64;
}

/// JavaScript `String.prototype.trim`.
pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(js_space)
}

/// JavaScript WhiteSpace or LineTerminator (`\s`): Unicode White_Space
/// without U+0085, plus U+FEFF.
pub(crate) fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `queryContent`: validate the fields input routing reads.
pub(crate) fn query_content(value: Option<&Value>) -> Result<Vec<Value>, String> {
    let Some(values) = value.and_then(Value::as_array).filter(|values| !values.is_empty()) else {
        return Err("session/query requires a non-empty contentBlocks array".into());
    };
    let mut blocks = Vec::with_capacity(values.len());
    for value in values {
        let Some(map) = value.as_object() else {
            return Err("SDK content blocks require a string type".into());
        };
        let Some(kind) = map.get("type").and_then(Value::as_str) else {
            return Err("SDK content blocks require a string type".into());
        };
        if kind == "text" {
            if !map.get("text").is_some_and(Value::is_string)
                || map.keys().any(|key| key != "type" && key != "text")
            {
                return Err("SDK text blocks require only type and string text".into());
            }
            blocks.push(value.clone());
            continue;
        }
        if kind == "image" && map.contains_key("data") {
            let mime = map.get("mimeType").and_then(Value::as_str);
            let valid = map["data"].is_string()
                && matches!(mime, Some("image/png" | "image/jpeg" | "image/webp" | "image/gif"))
                && !map.get("name").is_some_and(|name| !name.is_string())
                && map
                    .keys()
                    .all(|key| matches!(key.as_str(), "type" | "data" | "mimeType" | "name"));
            if !valid {
                return Err("SDK encoded images require string data, a supported mimeType and an optional string name".into());
            }
            let mut image = Map::new();
            image.insert("type".into(), "image".into());
            image.insert("data".into(), map["data"].clone());
            image.insert("mimeType".into(), map["mimeType"].clone());
            if let Some(name) = map.get("name") {
                image.insert("name".into(), name.clone());
            }
            blocks.push(Value::Object(image));
            continue;
        }
        if kind == "image" && !map.get("attachment").is_some_and(Value::is_object) {
            return Err(
                "SDK image blocks require encoded data or a durable attachment reference".into(),
            );
        }
        blocks.push(value.clone());
    }
    let blank = blocks.iter().all(|block| {
        block["type"] == "text" && js_trim(block["text"].as_str().unwrap_or_default()).is_empty()
    });
    if blank {
        return Err("session/query requires non-blank text or non-text content".into());
    }
    Ok(blocks)
}

/// `BUILTINS` of @deepseek-ai/dsh-commands/builtin: capability, definition id, Chinese token.
const BUILTINS: [(&str, &str, &str); 6] = [
    ("goal", "@deepseek-ai/dsh-command-goal", "目标"),
    ("plan", "@deepseek-ai/dsh-plan-mode", "计划"),
    ("feedback", "@deepseek-ai/dsh-command-feedback", "反馈"),
    ("compact", "@deepseek-ai/dsh-command-compact", "压缩"),
    ("permission", "@deepseek-ai/dsh-permission-presets", "权限"),
    ("export", "@deepseek-ai/dsh-session-log-export", "导出"),
];

/// `resolveCommand`: an exact name first, then a first-party alias.
fn resolve_command<'a>(token: &str, descriptors: &'a [Value]) -> Option<&'a Value> {
    if let Some(exact) = descriptors.iter().find(|d| d["name"] == token) {
        return Some(exact);
    }
    let (_, definition, _) = BUILTINS
        .iter()
        .find(|(name, _, zh)| *zh == token || *name == token)?;
    descriptors.iter().find(|d| d["definitionId"] == *definition)
}

/// `builtinCommandName`.
fn builtin_name(descriptor: &Value) -> Option<&'static str> {
    BUILTINS
        .iter()
        .find(|(_, definition, _)| descriptor["definitionId"] == *definition)
        .map(|(name, _, _)| *name)
}

/// `queryCommand`: the supported command line in its registered name, or `None`.
pub(crate) fn query_command(text: &str, descriptors: &[Value]) -> Option<String> {
    let trimmed = js_trim(text);
    if !trimmed.starts_with('/') {
        return None;
    }
    let separator = trimmed.char_indices().find(|(_, c)| js_space(*c)).map(|(i, _)| i);
    let name = &trimmed[1..separator.unwrap_or(trimmed.len())];
    let descriptor = resolve_command(name, descriptors)?;
    let registered = descriptor["name"].as_str()?;
    let builtin = builtin_name(descriptor);
    let raw_input = match separator {
        None => String::new(),
        Some(index) => {
            let rest = &trimmed[index..];
            let first = rest.chars().next().unwrap_or(' ');
            if matches!(first, ' ' | '\t' | '\r' | '\n') {
                rest.to_owned()
            } else {
                format!(" {}", &rest[first.len_utf8()..])
            }
        }
    };
    match builtin {
        Some("compact") if separator.is_none() => Some(format!("/{registered}")),
        Some("permission") if separator.is_some() => Some(format!("/{registered}{raw_input}")),
        Some("plan" | "goal") => Some(format!("/{registered}{raw_input}")),
        _ => None,
    }
}

/// `queryCommandImages`: the encoded images beside the command's text block.
pub(crate) fn query_command_images(blocks: &[Value], text_index: usize) -> Result<Vec<Value>, String> {
    let mut images = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if index == text_index {
            continue;
        }
        if block["type"] != "image" || block.get("data").is_none() {
            return Err(
                "Native SDK commands require one text block and optional encoded image blocks"
                    .into(),
            );
        }
        images.push(block.clone());
    }
    Ok(images)
}

#[derive(Default)]
struct State {
    command_id: Option<String>,
    result: Option<CommandResult>,
    closed: bool,
    input: bool,
    input_idle: bool,
    goal_id: Option<String>,
    goal_outcome: Option<&'static str>,
    response: Option<String>,
    turn_reason: Option<String>,
    listeners: Vec<Effect>,
}

/// One command's SDK completion observer (`QueryActivity`).
pub(crate) struct QueryActivity {
    me: Weak<QueryActivity>,
    token: u64,
    agent: Arc<Agent>,
    transport: Transport,
    registry: Weak<Mutex<Vec<Arc<QueryActivity>>>>,
    state: Mutex<State>,
}

static TOKENS: AtomicU64 = AtomicU64::new(1);

fn same(handle: &AgentRef, agent: &Arc<Agent>) -> bool {
    Arc::as_ptr(handle) as *const u8 == Arc::as_ptr(agent) as *const u8
}

/// `extractTextContent`: the concatenated text blocks.
fn text_content(content: &Value) -> String {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect()
}

impl QueryActivity {
    /// Subscribe before the native command starts.
    pub(crate) fn observe(server: &SdkServer, agent: &Arc<Agent>) -> Result<Arc<Self>, String> {
        let activity = Arc::new_cyclic(|me| QueryActivity {
            me: me.clone(),
            token: TOKENS.fetch_add(1, Ordering::Relaxed),
            agent: agent.clone(),
            transport: server.transport.clone(),
            registry: Arc::downgrade(&server.activities),
            state: Mutex::default(),
        });
        let ctx = &server.ctx;
        let mut listeners = Vec::new();
        let weak = activity.me.clone();
        listeners.push(ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            if let Some(activity) = weak.upgrade().filter(|a| same(agent, &a.agent)) {
                activity.session_event(event);
            }
        }))?);
        let weak = activity.me.clone();
        listeners.push(ctx.on::<AgentStatus>(Arc::new(move |agent: &AgentRef, _status: &str| {
            if let Some(activity) = weak.upgrade().filter(|a| same(agent, &a.agent)) {
                activity.check();
            }
        }))?);
        let weak = activity.me.clone();
        listeners.push(ctx.on::<AgentError>(Arc::new(
            move |agent: &AgentRef, _turn: u64, _step: u64, _error: &str| {
                if let Some(activity) = weak.upgrade().filter(|a| same(agent, &a.agent)) {
                    let mut state = activity.state.lock().unwrap();
                    if state.input || state.goal_id.is_some() {
                        state.turn_reason = Some("error".into());
                    }
                }
            },
        ))?);
        let weak = activity.me.clone();
        listeners.push(ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            if let Some(activity) = weak.upgrade().filter(|a| same(agent, &a.agent)) {
                activity.finish(
                    "error",
                    "The Session Agent was disposed before the input finished.".into(),
                );
            }
        }))?);
        activity.state.lock().unwrap().listeners = listeners;
        Ok(activity)
    }

    pub(crate) fn token(&self) -> u64 {
        self.token
    }

    fn session_event(&self, event: &Value) {
        {
            let mut state = self.state.lock().unwrap();
            // Interim (spine ask 30): task-local ownership; see the module note.
            let own = state.result.is_none()
                && INVOCATION.try_with(|token| *token == self.token).unwrap_or(false);
            let data = &event["data"];
            match event["type"].as_str().unwrap_or_default() {
                "command/run" if own => {
                    if state.command_id.is_none() {
                        state.command_id = data["commandId"].as_str().map(str::to_owned);
                    }
                }
                "agent/inbox/spliced" if own => {
                    let user = data["inserted"]
                        .as_array()
                        .is_some_and(|inserted| inserted.iter().any(|m| m["source"]["kind"] == "user"));
                    if user {
                        state.input = true;
                    }
                }
                "goal/change" => {
                    let operation = data["operation"].as_str().unwrap_or_default();
                    if own && (operation == "create" || operation == "resume") {
                        state.goal_id = data["goal"]["id"].as_str().map(str::to_owned);
                    }
                    if operation == "clear" {
                        if data["cleared"]["id"].as_str().is_some()
                            && data["cleared"]["id"].as_str() == state.goal_id.as_deref()
                        {
                            state.goal_outcome.get_or_insert("aborted");
                        }
                    } else if data["goal"]["id"].as_str().is_some()
                        && data["goal"]["id"].as_str() == state.goal_id.as_deref()
                        && data["goal"]["phase"] != "active"
                    {
                        let outcome = match data["goal"]["phase"].as_str() {
                            Some("complete") => "completed",
                            Some("paused") => "aborted",
                            _ => "error",
                        };
                        state.goal_outcome.get_or_insert(outcome);
                    }
                }
                _ => {}
            }
            if state.input || state.goal_id.is_some() {
                match event["type"].as_str() {
                    Some("assistant/message") => {
                        state.response = Some(text_content(&data["message"]["content"]));
                    }
                    Some("turn/end") => {
                        state.turn_reason = data["reason"]["kind"].as_str().map(str::to_owned);
                    }
                    _ => {}
                }
            }
        }
        self.check();
    }

    /// Retain native settlement; admitted input waits through the agent's idle.
    pub(crate) fn accept(&self, execution: &CommandExecution) {
        let input = {
            let mut state = self.state.lock().unwrap();
            state.command_id = Some(execution.command_id.clone());
            state.result = Some(execution.result.clone());
            state.input
        };
        if input {
            if let Some(activity) = self.me.upgrade() {
                tokio::spawn(async move {
                    activity.agent.when_idle().await;
                    {
                        let mut state = activity.state.lock().unwrap();
                        if state.closed {
                            return;
                        }
                        state.input_idle = true;
                    }
                    activity.check();
                });
            }
        }
        self.check();
    }

    /// Release every listener (request failure or server shutdown).
    pub(crate) fn close(&self) {
        let listeners = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return;
            }
            state.closed = true;
            std::mem::take(&mut state.listeners)
        };
        self.release(listeners);
    }

    fn release(&self, listeners: Vec<Effect>) {
        for listener in listeners {
            listener.dispose();
        }
        if let Some(registry) = self.registry.upgrade() {
            registry
                .lock()
                .unwrap()
                .retain(|current| !std::ptr::eq(Arc::as_ptr(current), self));
        }
    }

    fn check(&self) {
        let outcome = {
            let state = self.state.lock().unwrap();
            let Some(result) = state.result.as_ref().filter(|_| !state.closed) else {
                return;
            };
            let turn_reason = state.turn_reason.clone().unwrap_or_else(|| "completed".into());
            if let CommandResult::Error { text } = result {
                Some(("error".to_owned(), text.clone()))
            } else if state.input && !state.input_idle {
                None
            } else if state.goal_id.is_some() {
                match state.goal_outcome {
                    None => None,
                    Some(_) if self.agent.status() != AgentStatusKind::Idle => None,
                    Some(outcome) => {
                        let reason = if outcome == "completed" { turn_reason } else { outcome.to_owned() };
                        let response = state.response.clone().filter(|text| !text.is_empty());
                        Some((reason, response.unwrap_or_default()))
                    }
                }
            } else if state.input {
                Some((turn_reason, state.response.clone().unwrap_or_default()))
            } else {
                let text = match result {
                    CommandResult::Success { text, .. } => text.clone().unwrap_or_default(),
                    CommandResult::Error { text } => text.clone(),
                };
                Some(("completed".to_owned(), text))
            }
        };
        if let Some((reason, response)) = outcome {
            self.finish(&reason, response);
        }
    }

    fn finish(&self, reason: &str, response: String) {
        // Closing and writing under the lock `close` takes makes the
        // completion exactly-once, and a `close` that returns has either
        // prevented it or seen it written (no send after teardown).
        let listeners = {
            let mut state = self.state.lock().unwrap();
            if state.closed {
                return;
            }
            state.closed = true;
            if let Some(command_id) = state.command_id.clone() {
                self.transport.notify(
                    "session.query.completed",
                    json!({
                        "sessionId": self.agent.id(), "commandId": command_id,
                        "finishReason": reason, "finalResponse": response,
                    }),
                );
            }
            std::mem::take(&mut state.listeners)
        };
        self.release(listeners);
    }
}
