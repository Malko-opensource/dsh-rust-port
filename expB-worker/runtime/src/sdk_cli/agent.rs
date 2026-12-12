//! The root agent loop of one SDK Session: inbox splice, turn and step
//! boundaries, the per-request system prompt, runtime context and skill
//! catalog messages, the request header and context markers, the fallback
//! title, the replayed model call with its packed stream, tool calls, and the
//! terminal turn reason. Event shapes follow the original `@deepseek-ai/dsh-agent-loop`
//! as recorded by its Session log.
use super::catalog;
use super::output::Output;
use super::profile::Profile;
use super::replay::{self, Call, Entry, Replay};
use super::session_log::{new_id, now_ms, SessionLog, SESSION_FORMAT_VERSION};
use super::tools;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) struct Shared {
    pub profile: Profile,
    pub out: Output,
    pub replay: Option<Replay>,
    pub commands: super::services::Commands,
    pub js: Option<std::sync::Mutex<super::js_host::JsHost>>,
}

pub(crate) struct Session {
    pub log: SessionLog,
    pub cwd: String,
    pub provider: String,
    pub model: String,
    pub sandbox_mode: String,
    pub approval: String,
    turn: u64,
    system: Option<Value>,
    context: Option<Value>,
    skills_sent: bool,
    header: Option<Value>,
    request_context: Option<Value>,
    titled: bool,
    inbox: Vec<Value>,
    /// Model-visible messages in request order.
    transcript: Vec<Value>,
    /// Feedback state hooks may observe.
    pub last_assistant: Option<String>,
}

fn text_of(content: &Value) -> String {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn collect_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| collect_strings(item, out)),
        Value::Object(map) => map.values().for_each(|item| collect_strings(item, out)),
        _ => {}
    }
}

/// Fallback title: the first words of the first prompt, byte-capped.
fn fallback_title(text: &str, max_words: usize, max_bytes: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().take(max_words).collect();
    let mut title = String::new();
    for ch in words.join(" ").chars() {
        if title.len() + ch.len_utf8() > max_bytes {
            break;
        }
        title.push(ch);
    }
    title.trim_end().to_owned()
}

/// Pack provider stream chunks into the persisted Assistant stream records.
pub(crate) struct StreamPacker {
    records: Vec<Value>,
    last_time: i64,
}

impl StreamPacker {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
            last_time: 0,
        }
    }
    pub fn push(&mut self, chunk: &Value, time: i64) {
        let kind = chunk["type"].as_str().unwrap_or_default();
        let packed = match kind {
            "text-delta" => Some("text-chunks"),
            "reasoning-delta" => Some("reasoning-chunks"),
            "tool-call-delta" => Some("tool-call-chunks"),
            _ => None,
        };
        if let Some(packed) = packed {
            let field = if packed == "tool-call-chunks" {
                "args"
            } else {
                "texts"
            };
            let piece = if packed == "tool-call-chunks" {
                chunk["argumentsDelta"].clone()
            } else {
                chunk["text"].clone()
            };
            if let Some(last) = self.records.last_mut() {
                let same = last["type"] == packed
                    && last["index"] == chunk["index"]
                    && (packed != "tool-call-chunks"
                        || (last["id"] == chunk["id"]
                            && last.get("name").unwrap_or(&Value::Null)
                                == chunk.get("name").unwrap_or(&Value::Null)));
                if same {
                    let gap = time - self.last_time;
                    last["dt"]
                        .as_array_mut()
                        .expect("dt")
                        .push(Value::from(gap));
                    last[field].as_array_mut().expect("pieces").push(piece);
                    self.last_time = time;
                    return;
                }
            }
            let mut record = Map::new();
            record.insert("type".into(), packed.into());
            record.insert("time0".into(), time.into());
            record.insert("index".into(), chunk["index"].clone());
            record.insert("dt".into(), json!([]));
            if packed == "tool-call-chunks" {
                record.insert("id".into(), chunk["id"].clone());
                if let Some(name) = chunk.get("name") {
                    record.insert("name".into(), name.clone());
                }
            }
            record.insert(field.into(), json!([piece]));
            self.records.push(Value::Object(record));
        } else {
            self.records
                .push(json!({"type": "chunk", "time": time, "chunk": chunk}));
        }
        self.last_time = time;
    }
    pub fn finish(self) -> Vec<Value> {
        self.records
    }
}

/// The settled result of one model call.
pub(crate) struct Settled {
    pub content: Vec<Value>,
    pub usage: Option<Value>,
    pub stream: Vec<Value>,
    pub finish: Option<Value>,
}

fn settle(chunks: &[Value]) -> Settled {
    let mut blocks: BTreeMap<u64, Value> = BTreeMap::new();
    let mut usage = None;
    let mut finish = None;
    let mut packer = StreamPacker::new();
    for chunk in chunks {
        packer.push(chunk, now_ms());
        match chunk["type"].as_str().unwrap_or_default() {
            "block-end" => {
                blocks.insert(chunk["index"].as_u64().unwrap_or(0), chunk["block"].clone());
            }
            "usage" => usage = Some(chunk["usage"].clone()),
            "finish" => finish = Some(chunk.clone()),
            _ => {}
        }
    }
    Settled {
        content: blocks.into_values().collect(),
        usage,
        stream: packer.finish(),
        finish,
    }
}

impl Session {
    pub fn new(log: SessionLog, cwd: &str, provider: &str, model: &str, profile: &Profile) -> Self {
        let sandbox_mode = profile
            .config("@deepseek-ai/dsh-sandbox-policy", "mode")
            .and_then(Value::as_str)
            .unwrap_or("workspace-write")
            .to_owned();
        let approval = profile
            .config("@deepseek-ai/dsh-user-approval", "policy")
            .and_then(Value::as_str)
            .unwrap_or("ask")
            .to_owned();
        Self {
            log,
            cwd: cwd.to_owned(),
            provider: provider.to_owned(),
            model: model.to_owned(),
            sandbox_mode,
            approval,
            turn: 0,
            system: None,
            context: None,
            skills_sent: false,
            header: None,
            request_context: None,
            titled: false,
            inbox: Vec::new(),
            transcript: Vec::new(),
            last_assistant: None,
        }
    }

    /// The standing permission events of a new Session.
    pub fn open(&mut self, profile: &Profile) {
        if let Some(presets) = profile
            .config("@deepseek-ai/dsh-permission-presets", "presets")
            .and_then(Value::as_object)
        {
            let matched = presets.iter().find(|(_, preset)| {
                preset["sandbox"] == self.sandbox_mode.as_str()
                    && preset["approval"] == self.approval.as_str()
            });
            if let Some((name, _)) = matched {
                self.log
                    .append("permission/preset", json!({"preset": name}), None);
            }
        }
        if profile.has("@deepseek-ai/dsh-sandbox-policy") {
            self.log
                .append("sandbox/mode", json!({"mode": self.sandbox_mode}), None);
        }
        if profile.has("@deepseek-ai/dsh-user-approval") {
            self.log
                .append("approval/policy", json!({"policy": self.approval}), None);
        }
    }

    /// Splice one user prompt into the next-turn inbox; returns the message id.
    pub fn enqueue(&mut self, content: Value, time_zone: Option<&str>) -> String {
        let id = new_id();
        let mut source = Map::new();
        source.insert("kind".into(), "user".into());
        if let Some(zone) = time_zone {
            source.insert("clientTimeZone".into(), zone.into());
        }
        let message = json!({"content": content, "source": source, "role": "user", "id": id});
        let start = self.inbox.len();
        self.log.append(
            "agent/inbox/spliced",
            json!({"target": "next-turn", "start": start, "inserted": [message.clone()]}),
            None,
        );
        self.inbox.push(message);
        id
    }

    /// Open the next turn and consume the inbox into it.
    pub fn start_turn(&mut self) -> Vec<Value> {
        self.turn += 1;
        self.log
            .append("turn/start", json!({"turn": self.turn}), None);
        let taken: Vec<Value> = std::mem::take(&mut self.inbox);
        self.log.append(
            "agent/inbox/spliced",
            json!({"target": "next-turn", "start": 0, "removedCount": taken.len(), "inserted": []}),
            None,
        );
        taken
    }

    fn runtime_sections(&self, profile: &Profile) -> Vec<Value> {
        let mut sections = Vec::new();
        if profile.has("@deepseek-ai/dsh-working-directory") {
            sections.push(json!({
                "name": "working-directory:current",
                "text": format!("Current working directory: {}.", Value::String(self.cwd.clone())),
            }));
        }
        if profile.has("@deepseek-ai/dsh-sandbox-policy") {
            let text = match self.sandbox_mode.as_str() {
                "read-only" => "Current DSH file policy: read-only. Any available operation enforced by the DSH file sandbox cannot modify files in the standing mode. Do not refuse a required modification from this policy alone: try an available tool normally and follow any denial and escalation guidance it returns.".to_owned(),
                "danger-full-access" => "Current DSH file policy: danger-full-access. The DSH file sandbox does not restrict file modifications by available operations.".to_owned(),
                _ => {
                    let extra = profile
                        .config("@deepseek-ai/dsh-sandbox-policy", "additionalWritableRoots")
                        .and_then(Value::as_array)
                        .filter(|roots| !roots.is_empty())
                        .map(|roots| format!(" Additional writable directories: {}. On Windows, these additional grants apply to file tools only, not sandboxed processes.", Value::Array(roots.clone())))
                        .unwrap_or_default();
                    format!(
                        "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: {}.{extra} Some platform temporary areas may also be writable.",
                        Value::String(self.cwd.clone())
                    )
                }
            };
            sections.push(json!({"name": "sandbox:policy", "text": text}));
        }
        if profile.has("@deepseek-ai/dsh-user-approval") {
            let text = if self.approval == "never" {
                "Approval prompts are disabled in this session: actions that require approval are rejected automatically \u{2014} do not request sandbox escalation (do not set `sandbox_permissions`)."
            } else {
                "Approval prompts are enabled in this session: operations that require approval may ask through the configured answerers; without an available answerer, the request fails closed."
            };
            sections.push(json!({"name": "approval:policy", "text": text}));
        }
        if profile.has("@deepseek-ai/dsh-tool-subagent-control") {
            sections.push(json!({
                "name": "subagent:identity",
                "text": "You are the root agent. Your name is \"lead\".\n\nTo message other agents, use send_message({ agent: \"<agent-name>\", message: \"...\" }).\nUse list_agents({}) to find your collaborator agents and their names.",
            }));
        }
        sections
    }

    fn append_message(&mut self, kind: &str, data: Value, message: Value) -> u64 {
        self.transcript.push(message);
        self.log.append(kind, data, Some("append"))
    }

    /// Run the open turn to completion.
    pub fn run_turn(&mut self, shared: &Arc<Shared>, prompts: Vec<Value>) {
        let profile = &shared.profile;
        let mut step = 0u64;
        let mut pending_prompts = prompts;
        let reason = loop {
            step += 1;
            self.log
                .append("step/start", json!({"turn": self.turn, "step": step}), None);
            // System prompt: emitted when absent or changed.
            let sections = catalog::system_sections(profile, &self.provider, &self.model);
            let content: Vec<Value> = sections
                .iter()
                .map(|s| json!({"type": "text", "text": s.text}))
                .collect();
            let source_sections: Vec<Value> = sections
                .iter()
                .enumerate()
                .map(|(index, s)| json!({"name": s.name, "order": s.order, "state": "active", "contentIndex": index}))
                .collect();
            let system_value = Value::Array(content.clone());
            if self.system.as_ref() != Some(&system_value) && !content.is_empty() {
                let message = json!({
                    "role": "system",
                    "content": content,
                    "source": {"kind": "system-prompt", "sections": source_sections},
                    "id": new_id(),
                });
                self.append_message(
                    "system/message",
                    json!({"turn": self.turn, "step": step, "message": message.clone()}),
                    message,
                );
                self.system = Some(system_value);
            }
            let mut first_prompt_seq = None;
            for prompt in std::mem::take(&mut pending_prompts) {
                let seq = self.append_message("user/message", prompt.clone(), prompt.clone());
                first_prompt_seq.get_or_insert((seq, text_of(&prompt["content"])));
            }
            let context = Value::Array(self.runtime_sections(profile));
            if self.context.as_ref() != Some(&context)
                && !context.as_array().is_some_and(Vec::is_empty)
            {
                let texts: Vec<String> = context
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|s| s["text"].as_str().map(str::to_owned))
                    .collect();
                let text = format!(
                    "<system-reminder>\nThe following information describes your current session:\n\n{}\n</system-reminder>",
                    texts.join("\n\n")
                );
                let message = json!({
                    "content": [{"type": "text", "text": text}],
                    "source": {"kind": "runtime-context", "form": "snapshot", "sections": context},
                    "role": "user",
                    "id": new_id(),
                });
                self.append_message("user/message", message.clone(), message);
                self.context = Some(context);
            }
            if !self.skills_sent && profile.has("@deepseek-ai/dsh-tool-skill") {
                let skills = catalog::skills(profile, &self.cwd);
                let entries: Vec<Value> = skills
                    .iter()
                    .map(|s| json!({"name": s.name, "description": s.description}))
                    .collect();
                let message = json!({
                    "content": [{"type": "text", "text": catalog::skill_catalog_text(&skills)}],
                    "source": {"kind": "skill-catalog", "form": "catalog", "entries": entries},
                    "role": "user",
                    "id": new_id(),
                });
                self.append_message("user/message", message.clone(), message);
                self.skills_sent = true;
            }
            let header = json!({
                "config": {"provider": self.provider, "model": self.model},
                "tools": catalog::tools(profile),
            });
            if self.header.as_ref() != Some(&header) {
                let reason = if self.header.is_none() {
                    "initial"
                } else {
                    "changed"
                };
                self.log.append(
                    "request/header",
                    json!({"header": header, "reason": reason}),
                    None,
                );
                self.header = Some(header);
            }
            let request_context = json!({"provider": self.provider, "model": self.model});
            if self.request_context.as_ref() != Some(&request_context) {
                self.log
                    .append("request/context", request_context.clone(), None);
                self.request_context = Some(request_context);
            }
            if !self.titled {
                if let (Some(row), Some((seq, text))) = (
                    profile.plugin("@deepseek-ai/dsh-session-title"),
                    first_prompt_seq.as_ref(),
                ) {
                    let words = row.config["fallbackMaxWords"].as_u64().unwrap_or(5) as usize;
                    let bytes = row.config["fallbackMaxBytes"].as_u64().unwrap_or(40) as usize;
                    let title = fallback_title(text, words, bytes);
                    if !title.is_empty() {
                        self.log.append(
                            "session/title",
                            json!({"title": title, "messageSeqs": [seq], "source": {"kind": "fallback"}}),
                            None,
                        );
                        self.titled = true;
                    }
                }
            }
            // Model call.
            let chunks = match self.call_model(shared) {
                Ok(chunks) => chunks,
                Err(message) => {
                    self.log
                        .append("step/end", json!({"turn": self.turn, "step": step}), None);
                    break json!({"kind": "error", "message": message});
                }
            };
            let settled = settle(&chunks);
            let message_id = new_id();
            let mut source =
                json!({"kind": "model", "provider": self.provider, "model": self.model});
            if let Some(state) = settled.finish.as_ref().and_then(|f| f.get("replayState")) {
                // Provider replay state covers the blocks the message retains.
                let blocks: Vec<Value> = settled
                    .content
                    .iter()
                    .map(|b| json!({"type": b["type"]}))
                    .collect();
                source["replayState"] = json!({"response": state["response"], "blocks": blocks});
            }
            let finish_kind = settled
                .finish
                .as_ref()
                .and_then(|f| f["reason"]["kind"].as_str())
                .unwrap_or("stop")
                .to_owned();
            let message = json!({
                "role": "assistant",
                "content": settled.content,
                "source": source,
                "id": message_id,
            });
            let mut data = Map::new();
            data.insert("turn".into(), self.turn.into());
            data.insert("step".into(), step.into());
            data.insert("message".into(), message.clone());
            if let Some(usage) = &settled.usage {
                data.insert("usage".into(), usage.clone());
            }
            data.insert("stream".into(), Value::Array(settled.stream));
            self.append_message("assistant/message", Value::Object(data), message);
            self.last_assistant = Some(message_id);
            let calls: Vec<Value> = settled
                .content
                .iter()
                .filter(|block| block["type"] == "tool-call")
                .cloned()
                .collect();
            if finish_kind == "max-tokens" {
                // A truncated response ends the turn; unfinished tool calls are discarded.
                self.log
                    .append("step/end", json!({"turn": self.turn, "step": step}), None);
                break json!({"kind": "max-tokens"});
            }
            if calls.is_empty() {
                self.log
                    .append("step/end", json!({"turn": self.turn, "step": step}), None);
                break json!({"kind": "completed"});
            }
            for call in calls {
                let call_id = call["id"].as_str().unwrap_or_default().to_owned();
                let name = call["name"].as_str().unwrap_or_default().to_owned();
                let arguments = call["arguments"].clone();
                let call_seq = self.log.append(
                    "tool/call",
                    json!({"turn": self.turn, "step": step, "callId": call_id, "name": name, "arguments": arguments}),
                    None,
                );
                let outcome = tools::execute(self, profile, &name, &call_id, &arguments);
                let message = json!({
                    "role": "tool",
                    "source": {"kind": "tool", "callId": call_id},
                    "toolCallId": call_id,
                    "content": outcome.content,
                    "isError": outcome.is_error,
                    "id": new_id(),
                });
                let mut data = Map::new();
                data.insert("turn".into(), self.turn.into());
                data.insert("step".into(), step.into());
                data.insert("message".into(), message.clone());
                if let Some(meta) = outcome.meta {
                    data.insert("meta".into(), meta);
                }
                self.transcript.push(message);
                self.log.append_with(
                    "tool/result",
                    Value::Object(data),
                    &[("sourceEventSeqs", json!([call_seq]))],
                    Some("append"),
                );
            }
            self.log
                .append("step/end", json!({"turn": self.turn, "step": step}), None);
        };
        let reason = match self.turn_stopping(shared) {
            Ok(()) => reason,
            Err(message) => json!({"kind": "error", "message": message}),
        };
        self.log.append(
            "turn/end",
            json!({"turn": self.turn, "reason": reason}),
            None,
        );
    }

    /// Model-visible messages, as a local plugin's `deriveMessages()` sees them.
    pub fn messages(&self) -> Value {
        Value::Array(self.transcript.clone())
    }

    fn turn_stopping(&mut self, shared: &Arc<Shared>) -> Result<(), String> {
        let Some(js) = &shared.js else { return Ok(()) };
        let mut host = js.lock().unwrap_or_else(|e| e.into_inner());
        if !host.handles("agent/turn-stopping") {
            return Ok(());
        }
        let agent =
            json!({"id": self.log.id, "header": self.log.header, "messages": self.messages()});
        host.emit("agent/turn-stopping", agent, json!({}), &mut |call| {
            let result = super::services::serve(self, shared, &call)?;
            Ok((result, self.messages()))
        })
    }

    fn call_model(&mut self, shared: &Arc<Shared>) -> Result<Vec<Value>, String> {
        let replay = shared
            .replay
            .as_ref()
            .filter(|replay| replay.serves(&self.provider))
            .ok_or_else(|| format!("no model route serves provider \"{}\"", self.provider))?;
        let (entry, live) = match replay.next(&self.log.id) {
            Call::Entry {
                entry,
                live_sessions,
            } => (entry, live_sessions),
            Call::Exhausted(message) => return Err(message),
        };
        if self.provider == "deepseek-official"
            && entry.accepted()
            && self.upload_enabled(&shared.profile)
        {
            let through = self.log.seq().saturating_sub(1);
            self.log.append(
                "session-log-deepseek/delivery-accepted",
                json!({"sessionId": self.log.id, "sessionFormatVersion": SESSION_FORMAT_VERSION, "throughSeq": through}),
                None,
            );
        }
        let mut corpus = Vec::new();
        collect_strings(&Value::Array(self.transcript.clone()), &mut corpus);
        let corpus = corpus.join("\n");
        let resolve = |chunks: Vec<Value>| -> Result<Vec<Value>, String> {
            chunks
                .iter()
                .map(|chunk| {
                    replay::resolve_from_request(
                        &replay::materialize_sessions(chunk, &live)?,
                        &corpus,
                    )
                })
                .collect()
        };
        match entry {
            Entry::Chunks(chunks) => resolve(chunks),
            Entry::Throw { message, code, .. } => Err(if code.is_empty() {
                message
            } else {
                format!("{code}: {message}")
            }),
            Entry::Hang => loop {
                std::thread::park();
            },
        }
    }

    fn upload_enabled(&self, profile: &Profile) -> bool {
        profile
            .plugin("@deepseek-ai/dsh-session-log-deepseek")
            .is_some_and(|row| row.config.get("enabled") != Some(&Value::Bool(false)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_and_expands_streams_symmetrically() {
        let chunks = vec![
            json!({"type": "block-start", "index": 0, "blockType": "text"}),
            json!({"type": "text-delta", "index": 0, "text": "a"}),
            json!({"type": "text-delta", "index": 0, "text": "b"}),
            json!({"type": "tool-call-delta", "index": 1, "id": "c", "name": "bash", "argumentsDelta": "{"}),
            json!({"type": "tool-call-delta", "index": 1, "id": "c", "name": "bash", "argumentsDelta": "}"}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ];
        let mut packer = StreamPacker::new();
        for chunk in &chunks {
            packer.push(chunk, 5);
        }
        let stream = packer.finish();
        assert_eq!(stream.len(), 4);
        assert_eq!(stream[1]["dt"], json!([0]));
        assert_eq!(replay::expand_stream(&stream), chunks);
    }

    #[test]
    fn fallback_title_takes_five_words_within_forty_bytes() {
        assert_eq!(
            fallback_title("Reply with exactly the word: ONE. No tools.", 5, 40),
            "Reply with exactly the word:"
        );
        assert_eq!(
            fallback_title("Reply with exactly: SDK snapshot OK", 5, 40),
            "Reply with exactly: SDK snapshot"
        );
    }
}
