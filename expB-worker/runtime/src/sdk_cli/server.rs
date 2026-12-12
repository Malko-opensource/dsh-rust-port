//! The SDK JSON-RPC 2.0 server over stdio, ported from
//! `@deepseek-ai/dsh-sdk-server` (packages/sdk/server/src/server.ts): one
//! newline-delimited request per line on stdin; responses and
//! `session.event` / `session.status` notifications on stdout.
use super::agent::{Session, Shared};
use super::output::Output;
use super::profile::Profile;
use super::replay::Replay;
use super::session_log::{Compression, SessionLog};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::BufRead;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const INTERNAL_ERROR: i64 = -32603;
const PARSE_ERROR: i64 = -32700;

struct Init {
    cwd: String,
    provider: String,
    model: String,
}

pub(crate) struct Server {
    shared: Arc<Shared>,
    init: Option<Init>,
    sessions: HashMap<String, Arc<Mutex<Session>>>,
    turns: Vec<std::thread::JoinHandle<()>>,
    pending_id: Option<Value>,
}

fn param<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params[key]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("{key} must be a non-empty string"))
}

impl Server {
    pub fn new(profile: Profile) -> Result<Self, String> {
        let replay = match profile.plugin("@deepseek-ai/dsh-llm-replay") {
            Some(row) => Some(Replay::load(&row.config, &profile.env)?),
            None => None,
        };
        let local: Vec<(String, Value)> = profile
            .rows
            .iter()
            .filter(|row| super::js_host::is_local(&row.name))
            .map(|row| (row.name.clone(), row.config.clone()))
            .collect();
        let js = super::js_host::JsHost::start(&local)?.map(Mutex::new);
        Ok(Self {
            shared: Arc::new(Shared {
                profile,
                out: Output::stdout(),
                replay,
                commands: super::services::Commands::new(),
                js,
            }),
            init: None,
            sessions: HashMap::new(),
            turns: Vec::new(),
            pending_id: None,
        })
    }

    fn storage(&self) -> (Option<PathBuf>, Compression) {
        let profile = &self.shared.profile;
        let Some(row) = profile.plugin("@deepseek-ai/dsh-session-persistence-jsonl") else {
            return (None, Compression::None);
        };
        let root = row
            .config
            .get("root")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or_else(|| profile.home.join("sessions"));
        let compression = match row.config.get("compression").and_then(Value::as_str) {
            Some("none") => Compression::None,
            _ => Compression::Zstd,
        };
        (Some(root), compression)
    }

    fn session(&mut self, id: &str) -> Result<Arc<Mutex<Session>>, String> {
        if let Some(session) = self.sessions.get(id) {
            return Ok(session.clone());
        }
        let init = self.init.as_ref().ok_or("SDK server is not initialized")?;
        let (root, compression) = self.storage();
        let log = SessionLog::create(
            root.as_deref(),
            compression,
            id,
            &init.cwd,
            self.shared.out.clone(),
        )?;
        let mut session = Session::new(
            log,
            &init.cwd,
            &init.provider,
            &init.model,
            &self.shared.profile,
        );
        session.open(&self.shared.profile);
        let session = Arc::new(Mutex::new(session));
        self.sessions.insert(id.to_owned(), session.clone());
        Ok(session)
    }

    fn handle(
        &mut self,
        method: &str,
        params: &Value,
        id: Option<Value>,
        respond: &dyn Fn(Result<Value, String>),
    ) {
        match method {
            "initialize" => {
                let result = (|| {
                    let cwd = param(params, "cwd")?;
                    let cwd = std::fs::canonicalize(cwd)
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_else(|_| cwd.to_owned());
                    self.init = Some(Init {
                        cwd,
                        provider: param(params, "provider")?.to_owned(),
                        model: param(params, "model")?.to_owned(),
                    });
                    Ok(
                        json!({"serverInfo": {"name": "deepseek-harness-sdk-runtime", "version": "0.0.1"}}),
                    )
                })();
                respond(result);
            }
            "session/query" | "session/prompt" => {
                let session_id = match param(params, "sessionId") {
                    Ok(id) => id.to_owned(),
                    Err(_) => {
                        return respond(Err(
                            "session/query requires a non-empty sessionId and contentBlocks, with an optional timeZone".into(),
                        ))
                    }
                };
                let session = match self.session(&session_id) {
                    Ok(session) => session,
                    Err(e) => return respond(Err(e)),
                };
                let content = params["contentBlocks"].clone();
                let time_zone = params["timeZone"].as_str().map(str::to_owned);
                // The request waits for a running turn on its own thread, so
                // the reader keeps serving shutdown and end of input.
                let shared = self.shared.clone();
                let request = id;
                self.turns.push(std::thread::spawn(move || {
                    let respond = |result: Result<Value, String>| {
                        let Some(request) = &request else { return };
                        match result {
                            Ok(value) => shared.out.result(request, value),
                            Err(message) => shared.out.error(request, INTERNAL_ERROR, &message),
                        }
                    };
                    let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
                    let command = content
                        .as_array()
                        .filter(|blocks| blocks.len() == 1 && blocks[0]["type"] == "text")
                        .and_then(|blocks| blocks[0]["text"].as_str())
                        .filter(|text| text.trim_start().starts_with('/'))
                        .map(str::to_owned);
                    if let Some(text) = command {
                        if let Ok(execution) =
                            super::services::execute_command(&mut guard, &shared, &text)
                        {
                            return respond(Ok(json!({"kind": "command", "execution": execution})));
                        }
                    }
                    let message_id = guard.enqueue(content, time_zone.as_deref());
                    shared.out.notify(
                        "session.status",
                        json!({"sessionId": session_id, "status": "running"}),
                    );
                    let prompts = guard.start_turn();
                    respond(Ok(json!({"kind": "prompt", "messageId": message_id})));
                    guard.run_turn(&shared, prompts);
                    shared.out.notify(
                        "session.status",
                        json!({"sessionId": session_id, "status": "idle"}),
                    );
                }));
            }
            "session/wait" => {
                self.pending_id = id;
                let Ok(id) = param(params, "sessionId") else {
                    return respond(Err("session/wait requires a sessionId string".into()));
                };
                let Some(session) = self.sessions.get(id).cloned() else {
                    return respond(Ok(json!({})));
                };
                let out = self.shared.out.clone();
                let request = self.pending_id.take();
                std::thread::spawn(move || {
                    drop(session.lock().unwrap_or_else(|e| e.into_inner()));
                    if let Some(request) = request {
                        out.result(&request, json!({}));
                    }
                });
            }
            "session/working-directory/get" => {
                let result = param(params, "sessionId").and_then(|id| {
                    let session = self.session(id)?;
                    let cwd = session
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .cwd
                        .clone();
                    Ok(json!({"path": cwd}))
                });
                respond(result);
            }
            "shutdown" => {
                for turn in self.turns.drain(..) {
                    if turn.is_finished() {
                        let _ = turn.join();
                    }
                }
                for session in self.sessions.values() {
                    if let Ok(mut guard) = session.try_lock() {
                        guard.log.close();
                    }
                }
                respond(Ok(json!({})));
            }
            other => respond(Err(format!(
                "unknown DeepSeek Harness SDK runtime method: {other}"
            ))),
        }
    }

    /// Serve stdin until EOF.
    pub fn serve(mut self) -> Result<(), String> {
        let out = self.shared.out.clone();
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let frame: Value = match serde_json::from_str(&line) {
                Ok(frame) => frame,
                Err(e) => {
                    out.error(&Value::Null, PARSE_ERROR, &format!("Parse error: {e}"));
                    continue;
                }
            };
            let Some(method) = frame["method"].as_str().map(str::to_owned) else {
                continue;
            };
            let id = frame.get("id").cloned();
            let params = frame.get("params").cloned().unwrap_or(Value::Null);
            let respond = |result: Result<Value, String>| {
                let Some(id) = &id else { return };
                match result {
                    Ok(value) => out.result(id, value),
                    Err(message) => out.error(id, INTERNAL_ERROR, &message),
                }
            };
            self.handle(&method, &params, id.clone(), &respond);
        }
        for session in self.sessions.values() {
            if let Ok(mut guard) = session.try_lock() {
                guard.log.close();
            }
        }
        Ok(())
    }
}
