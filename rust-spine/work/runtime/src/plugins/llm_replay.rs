//! `@deepseek-ai/dsh-llm-replay` (packages/test-support/llm-replay): a
//! keyless model route for recorded sessions. With configured providers it
//! registers an adapter for them (`llm.registerAdapter`); otherwise it
//! replaces every call through an `llm/stream` listener.
//!
//! One script per recorded Session log: every Assistant settlement
//! (`assistant/message` or `assistant/attempt`) contributes its embedded
//! stream, and a `compaction/summary` marked `llmStreamCall` contributes a
//! canonical stream of its `rawOutput`. Scripts are ordered by `createdAt`
//! (the primary log wins ties) and bind to live sessions in first-call order.
//! An override sidecar either replaces the derived script (bare array) or
//! patches call positions (`{ "patches": [{ "at", "entry" }] }`).
use super::core::DeepseekApiExtensions;
use super::FnPlugin;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::llm::{
    failure_chunk, Adapter, BoxStream, ChunkStream, Chunks, GenerateOptions, LlmStream, ModelInfo,
};
use crate::plugin_host::registries::{aborted, llm::Llm};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub enum Entry {
    Chunks(Vec<Value>),
    Throw {
        chunks: Vec<Value>,
        message: String,
        code: String,
        accepted: Option<bool>,
    },
    Hang,
}

impl Entry {
    /// Whether the call reached the provider's post-2xx commit point.
    pub fn accepted(&self) -> bool {
        match self {
            Entry::Chunks(_) | Entry::Hang => true,
            Entry::Throw {
                chunks, accepted, ..
            } => accepted.unwrap_or(!chunks.is_empty()),
        }
    }
}

struct Script {
    created_at: f64,
    primary: bool,
    entries: Vec<Entry>,
}

/// Expand packed Assistant stream records into ordered stream chunks.
pub fn expand_stream(stream: &[Value]) -> Vec<Value> {
    let mut chunks = Vec::new();
    for record in stream {
        let kind = record["type"].as_str().unwrap_or_default();
        match kind {
            "chunk" => chunks.push(record["chunk"].clone()),
            "text-chunks" | "reasoning-chunks" => {
                let delta = if kind == "text-chunks" {
                    "text-delta"
                } else {
                    "reasoning-delta"
                };
                for text in record["texts"].as_array().into_iter().flatten() {
                    chunks.push(json!({"type": delta, "index": record["index"], "text": text}));
                }
            }
            "tool-call-chunks" => {
                for args in record["args"].as_array().into_iter().flatten() {
                    let mut chunk = serde_json::Map::new();
                    chunk.insert("type".into(), "tool-call-delta".into());
                    chunk.insert("index".into(), record["index"].clone());
                    chunk.insert("id".into(), record["id"].clone());
                    if let Some(name) = record.get("name") {
                        chunk.insert("name".into(), name.clone());
                    }
                    chunk.insert("argumentsDelta".into(), args.clone());
                    chunks.push(Value::Object(chunk));
                }
            }
            _ => {}
        }
    }
    chunks
}

/// Derive one replay entry per recorded model call.
pub fn derive_script(events: &[Value]) -> Result<Vec<Entry>, String> {
    let mut script = Vec::new();
    for event in events {
        let kind = event["type"].as_str().unwrap_or_default();
        let data = &event["data"];
        if kind == "compaction/summary" {
            if data["llmStreamCall"] == Value::Bool(true) {
                let raw = data["rawOutput"].as_array().ok_or(
                    "llm-replay: compaction/summary marks an LLM stream call without rawOutput",
                )?;
                let mut chunks = Vec::new();
                for (index, block) in raw.iter().enumerate() {
                    chunks.push(
                        json!({"type": "block-start", "index": index, "blockType": block["type"]}),
                    );
                    chunks.push(json!({"type": "block-end", "index": index, "block": block}));
                }
                if !data["usage"].is_null() {
                    chunks.push(json!({"type": "usage", "usage": data["usage"]}));
                }
                chunks.push(json!({"type": "finish", "reason": {"kind": "stop"}}));
                script.push(Entry::Chunks(chunks));
            }
            continue;
        }
        if kind != "assistant/message" && kind != "assistant/attempt" {
            continue;
        }
        let chunks = expand_stream(data["stream"].as_array().map_or(&[][..], Vec::as_slice));
        if chunks.is_empty() {
            continue;
        }
        if chunks.last().and_then(|c| c["type"].as_str()) != Some("finish") {
            return Err(format!(
                "llm-replay: model call {}/{} ended without a finish chunk (a thrown stream); this scenario needs a replay.override.json sidecar",
                data["turn"], data["step"]
            ));
        }
        script.push(Entry::Chunks(chunks));
    }
    Ok(script)
}

fn read_entry(value: &Value) -> Result<Entry, String> {
    let chunks = || value["chunks"].as_array().cloned().unwrap_or_default();
    match value["kind"].as_str() {
        Some("chunks") => Ok(Entry::Chunks(chunks())),
        Some("throw") => Ok(Entry::Throw {
            chunks: chunks(),
            message: value["message"].as_str().unwrap_or_default().to_owned(),
            code: value["code"].as_str().unwrap_or_default().to_owned(),
            accepted: value["accepted"].as_bool(),
        }),
        Some("hang") => Ok(Entry::Hang),
        _ => Err(format!("llm-replay: invalid override entry {value}")),
    }
}

/// Parse a Session fixture into its header and body events.
pub fn parse_log(text: &str) -> Result<(Value, Vec<Value>), String> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header: Value = serde_json::from_str(
        lines
            .next()
            .ok_or("session snapshot must start with a session header")?,
    )
    .map_err(|e| e.to_string())?;
    let events = lines
        .map(|line| serde_json::from_str(line).map_err(|e: serde_json::Error| e.to_string()))
        .collect::<Result<Vec<Value>, _>>()?;
    Ok((header, events))
}

fn load_script(path: &str, primary: bool) -> Result<Script, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("llm-replay: {path}: {e}"))?;
    let (header, events) = parse_log(&text)?;
    Ok(Script {
        created_at: header["createdAt"].as_f64().unwrap_or(0.0),
        primary,
        entries: derive_script(&events)?,
    })
}

struct Bound {
    entries: Vec<Entry>,
    cursor: usize,
}

pub struct Replay {
    scripts: Vec<Script>,
    state: Mutex<(HashMap<String, Bound>, usize, Vec<Option<String>>)>,
    pub providers: Vec<Value>,
}

pub enum Call {
    Entry {
        entry: Entry,
        live_sessions: Vec<Option<String>>,
    },
    Exhausted(String),
}

impl Replay {
    pub fn load(config: &Value, env: &HashMap<String, String>) -> Result<Self, String> {
        let file = config["file"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| env.get("DSH_SNAPSHOT_FILE").cloned())
            .filter(|file| !file.is_empty())
            .ok_or("llm-replay: a fixture path is required (Config.file or $DSH_SNAPSHOT_FILE)")?;
        let mut primary = load_script(&file, true)?;
        // An override path that does not exist leaves the derived script in place.
        let override_file = config["overrideFile"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| env.get("DSH_SNAPSHOT_OVERRIDE").cloned())
            .filter(|file| !file.is_empty() && std::path::Path::new(file).exists());
        if let Some(path) = override_file {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("llm-replay: {path}: {e}"))?;
            let doc: Value =
                serde_json::from_str(&text).map_err(|e| format!("llm-replay: {path}: {e}"))?;
            match &doc {
                Value::Array(entries) => {
                    primary.entries = entries.iter().map(read_entry).collect::<Result<_, _>>()?;
                }
                Value::Object(map) => {
                    for patch in map
                        .get("patches")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                    {
                        let at = patch["at"]
                            .as_u64()
                            .ok_or("llm-replay: override patch needs at")?
                            as usize;
                        let entry = read_entry(&patch["entry"])?;
                        if at == primary.entries.len() {
                            primary.entries.push(entry);
                        } else if at < primary.entries.len() {
                            primary.entries[at] = entry;
                        } else {
                            return Err(format!(
                                "llm-replay: override patch at {at} is beyond the script"
                            ));
                        }
                    }
                }
                _ => return Err(format!("llm-replay: invalid override {path}")),
            }
        }
        let child_files: Vec<String> = match config["childFiles"].as_array() {
            Some(files) => files
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            None => env
                .get("DSH_SNAPSHOT_CHILD_FILES")
                .filter(|value| !value.is_empty())
                .map(|value| {
                    std::env::split_paths(value)
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default(),
        };
        let mut scripts = vec![primary];
        for child in child_files {
            scripts.push(load_script(&child, false)?);
        }
        scripts.sort_by(|a, b| {
            a.created_at
                .partial_cmp(&b.created_at)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.primary.cmp(&a.primary))
        });
        let count = scripts.len();
        Ok(Self {
            scripts,
            state: Mutex::new((HashMap::new(), 0, vec![None; count])),
            providers: config["providers"].as_array().cloned().unwrap_or_default(),
        })
    }

    pub fn serves(&self, provider: &str) -> bool {
        self.providers.is_empty() || self.providers.iter().any(|p| p["id"] == provider)
    }

    /// Advance the calling session's cursor; a new session claims the next script.
    pub fn next(&self, session_id: &str) -> Call {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (bound, next_script, live) = &mut *state;
        if !bound.contains_key(session_id) {
            let Some(script) = self.scripts.get(*next_script) else {
                return Call::Exhausted(format!(
                    "llm-replay: a model call arrived from an unrecorded session (#{}); the scenario recorded only {} session(s) — re-record it",
                    *next_script + 1,
                    self.scripts.len()
                ));
            };
            live[*next_script] = Some(session_id.to_owned());
            *next_script += 1;
            bound.insert(
                session_id.to_owned(),
                Bound {
                    entries: script.entries.clone(),
                    cursor: 0,
                },
            );
        }
        let state = bound.get_mut(session_id).expect("bound replay session");
        let index = state.cursor;
        state.cursor += 1;
        match state.entries.get(index) {
            Some(entry) => Call::Entry { entry: entry.clone(), live_sessions: live.clone() },
            None => Call::Exhausted(format!(
                "llm-replay: script exhausted — session requested model call #{} but its script has only {}; re-record the scenario",
                index + 1,
                state.entries.len()
            )),
        }
    }
}

/// Replace `{{session:N}}` tokens with the live sessions bound at the same indexes.
pub fn materialize_sessions(value: &Value, live: &[Option<String>]) -> Result<Value, String> {
    Ok(match value {
        Value::String(text) if text.contains("{{session:") => {
            let mut out = String::new();
            let mut rest = text.as_str();
            while let Some(start) = rest.find("{{session:") {
                out.push_str(&rest[..start]);
                let tail = &rest[start + 10..];
                let end = tail.find("}}").ok_or("unterminated session token")?;
                let ordinal: usize = tail[..end].parse().map_err(|_| "invalid session token")?;
                let id = live
                    .get(ordinal.wrapping_sub(1))
                    .and_then(Option::as_ref)
                    .ok_or_else(|| format!("llm-replay: session token {{{{session:{ordinal}}}}} was used before that recorded session bound"))?;
                out.push_str(id);
                rest = &tail[end + 2..];
            }
            out.push_str(rest);
            Value::String(out)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|v| materialize_sessions(v, live))
                .collect::<Result<_, _>>()?,
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| Ok((k.clone(), materialize_sessions(v, live)?)))
                .collect::<Result<_, String>>()?,
        ),
        other => other.clone(),
    })
}

/// Resolve `{{fromRequest:<regex>}}` placeholders against the request corpus:
/// every string leaf of the request messages joined by newlines; the last
/// match wins and its first capture group (or the whole match) substitutes.
pub fn resolve_from_request(value: &Value, corpus: &str) -> Result<Value, String> {
    const OPEN: &str = "{{fromRequest:";
    Ok(match value {
        Value::String(text) if text.contains(OPEN) => {
            let mut out = String::new();
            let mut cursor = 0;
            while let Some(open) = text[cursor..].find(OPEN).map(|i| i + cursor) {
                let mut close = text[open + OPEN.len()..]
                    .find("}}")
                    .map(|i| i + open + OPEN.len())
                    .ok_or_else(|| {
                        format!("llm-replay: fromRequest placeholder is unterminated in {text:?}")
                    })?;
                while text[close + 2..].starts_with('}') {
                    close += 1;
                }
                let pattern = &text[open + OPEN.len()..close];
                let regex = regex::Regex::new(pattern).map_err(|e| {
                    format!("llm-replay: fromRequest has an invalid pattern {pattern:?}: {e}")
                })?;
                let last = regex.captures_iter(corpus).last().ok_or_else(|| {
                    format!("llm-replay: fromRequest pattern {pattern:?} matched nothing in the request")
                })?;
                out.push_str(&text[cursor..open]);
                out.push_str(
                    last.get(1)
                        .or_else(|| last.get(0))
                        .map_or("", |m| m.as_str()),
                );
                cursor = close + 2;
            }
            out.push_str(&text[cursor..]);
            Value::String(out)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|v| resolve_from_request(v, corpus))
                .collect::<Result<_, _>>()?,
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| Ok((k.clone(), resolve_from_request(v, corpus)?)))
                .collect::<Result<_, String>>()?,
        ),
        other => other.clone(),
    })
}

fn collect_strings(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| collect_strings(item, out)),
        Value::Object(map) => map.values().for_each(|item| collect_strings(item, out)),
        _ => {}
    }
}

/// One replayed call: chunks, then a recorded throw or a hang until abort.
struct Replayed {
    chunks: VecDeque<Value>,
    tail: Tail,
    options: GenerateOptions,
}

enum Tail {
    Done,
    Throw(String, String),
    Hang,
}

impl ChunkStream for Replayed {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(async move {
            if *self.options.signal.borrow() {
                return match std::mem::replace(&mut self.tail, Tail::Done) {
                    Tail::Done if self.chunks.is_empty() => None,
                    _ => {
                        self.chunks.clear();
                        Some(failure_chunk("aborted", "ABORTED", true))
                    }
                };
            }
            if let Some(chunk) = self.chunks.pop_front() {
                return Some(chunk);
            }
            match std::mem::replace(&mut self.tail, Tail::Done) {
                Tail::Done => None,
                Tail::Throw(message, code) => Some(failure_chunk(&message, &code, false)),
                Tail::Hang => {
                    aborted(&mut self.options.signal).await;
                    Some(failure_chunk("aborted", "ABORTED", true))
                }
            }
        })
    }
}

struct ReplayRoute {
    ctx: Context,
    replay: Replay,
    models: HashMap<(String, String), Value>,
    /// The configured provider rows, in order (`listModels`).
    providers: Vec<Value>,
    /// `providerRetryPolicy`: each provider's resolved `retryPolicy`, when
    /// configured.
    retry_policies: HashMap<String, Value>,
}

impl ReplayRoute {
    fn stream(&self, options: GenerateOptions) -> BoxStream {
        let (entry, live) = match self.replay.next(&options.session_id) {
            Call::Entry {
                entry,
                live_sessions,
            } => (entry, live_sessions),
            Call::Exhausted(message) => {
                return Box::new(Chunks([failure_chunk(&message, "UNKNOWN", false)].into()));
            }
        };
        let mut corpus = Vec::new();
        collect_strings(&options.body["messages"], &mut corpus);
        let corpus = corpus.join("\n");
        let resolve = |chunks: Vec<Value>| -> Result<VecDeque<Value>, String> {
            chunks
                .iter()
                .map(|chunk| resolve_from_request(&materialize_sessions(chunk, &live)?, &corpus))
                .collect()
        };
        if options.provider == "deepseek-official" && entry.accepted() {
            if let Some(extensions) = self
                .ctx
                .get::<DeepseekApiExtensions>("deepseekLlmApiExtensions")
            {
                if let Err(error) = extensions.accept(&options.session_id) {
                    return Box::new(Chunks([failure_chunk(&error, "UNKNOWN", false)].into()));
                }
            }
        }
        let (chunks, tail) = match entry {
            Entry::Chunks(chunks) => (resolve(chunks), Tail::Done),
            Entry::Throw {
                chunks,
                message,
                code,
                ..
            } => (resolve(chunks), Tail::Throw(message, code)),
            Entry::Hang => (
                Ok(VecDeque::from([
                    json!({"type": "block-start", "index": 0, "blockType": "text"}),
                    json!({"type": "text-delta", "index": 0, "text": "partial"}),
                ])),
                Tail::Hang,
            ),
        };
        match chunks {
            Ok(chunks) => Box::new(Replayed {
                chunks,
                tail,
                options,
            }),
            Err(error) => Box::new(Chunks([failure_chunk(&error, "UNKNOWN", false)].into())),
        }
    }
}

impl Adapter for ReplayRoute {
    fn model_info(&self, provider: &str, model: &str) -> Result<ModelInfo, String> {
        let Some(configured) = self.models.get(&(provider.to_owned(), model.to_owned())) else {
            return Ok(ModelInfo {
                retry_policy: self.retry_policies.get(provider).cloned(),
                ..ModelInfo::default()
            });
        };
        let mut defaults = serde_json::Map::new();
        if configured.get("defaultMaxTokens").is_some() {
            defaults.insert("maxTokens".into(), true.into());
        }
        if configured.get("defaultReasoningEffort").is_some() {
            defaults.insert("reasoningEffort".into(), true.into());
        }
        Ok(ModelInfo {
            context_window: configured.get("contextWindow").and_then(Value::as_u64),
            tool_update: configured
                .get("toolUpdate")
                .and_then(Value::as_str)
                .map(str::to_owned),
            system_updates_in_history: configured.get("systemPromptUpdate").is_some(),
            defaults: Value::Object(defaults),
            retry_policy: self.retry_policies.get(provider).cloned(),
            input_modalities: strings(configured.get("inputModalities")),
            default_max_tokens: configured.get("defaultMaxTokens").and_then(Value::as_u64),
            reasoning: strings(configured.get("reasoningEfforts")).map(|efforts| {
                crate::plugin_host::registries::llm::ReasoningInfo {
                    efforts,
                    default_effort: configured
                        .get("defaultReasoningEffort")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                }
            }),
        })
    }
    /// llm-replay `listModels` (index.ts:879): the configured models of
    /// the route, `name` defaulting to the id.
    fn list_models(&self, provider: &str) -> BoxFuture<'static, Result<Vec<Value>, String>> {
        let models = self
            .providers
            .iter()
            .filter(|row| row["id"].as_str() == Some(provider))
            .flat_map(|row| row["models"].as_array().cloned().unwrap_or_default())
            .map(|model| {
                let mut info = serde_json::Map::new();
                info.insert("provider".into(), provider.into());
                info.insert("id".into(), model["id"].clone());
                info.insert("name".into(), model.get("name").unwrap_or(&model["id"]).clone());
                for key in ["description", "inputModalities", "badge"] {
                    if let Some(value) = model.get(key) {
                        info.insert(key.into(), value.clone());
                    }
                }
                Value::Object(info)
            })
            .collect();
        Box::pin(async move { Ok(models) })
    }
    fn stream(&self, options: GenerateOptions) -> BoxStream {
        ReplayRoute::stream(self, options)
    }
}

fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let replay = Replay::load(&config, &ctx.facts().env)?;
    let providers = replay.providers.clone();
    let mut models = HashMap::new();
    for provider in &providers {
        let id = provider["id"].as_str().unwrap_or_default().to_owned();
        for model in provider["models"].as_array().into_iter().flatten() {
            models.insert(
                (
                    id.clone(),
                    model["id"].as_str().unwrap_or_default().to_owned(),
                ),
                model.clone(),
            );
        }
    }
    let mut retry_policies = HashMap::new();
    for provider in &providers {
        let id = provider["id"].as_str().unwrap_or_default();
        if let Some(config) = provider.get("retryPolicy") {
            let policy = crate::llm_retry::Policy::resolve(Some(config.clone()))
                .map_err(|error| format!("llm-replay: provider \"{id}\" retryPolicy: {error}"))?;
            retry_policies.insert(id.to_owned(), policy.to_json());
        }
    }
    let route = Arc::new(ReplayRoute {
        ctx: ctx.clone(),
        replay,
        models,
        providers: providers.clone(),
        retry_policies,
    });
    if providers.is_empty() {
        ctx.on::<LlmStream>(Arc::new(move |options: Arc<GenerateOptions>, _next| {
            route.stream((*options).clone())
        }))?;
    } else {
        let llm = ctx
            .get::<Llm>("llm")
            .ok_or("llm-replay: the llm service is unavailable")?;
        let ids = providers
            .iter()
            .filter_map(|p| p["id"].as_str().map(str::to_owned))
            .collect();
        llm.register_adapter(ctx, ids, route)?;
    }
    Ok(())
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-llm-replay").then(|| {
        Arc::new(FnPlugin {
            name: "@deepseek-ai/dsh-llm-replay",
            inject: &["llm"],
            apply,
        }) as Arc<dyn Plugin>
    })
}

fn strings(value: Option<&Value>) -> Option<Vec<String>> {
    value?.as_array().map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
}
