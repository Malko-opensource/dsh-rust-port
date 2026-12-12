//! `@deepseek-ai/dsh-sdk-jsonrpc-server` (packages/sdk/server/src/server.ts):
//! the SDK JSON-RPC 2.0 peer over stdio. One newline-delimited frame per
//! line on stdin; responses, `session.event` and `session.status`
//! notifications on stdout. The server owns no agent state: sessions are
//! agents of the `agents` service, events reach it through `session/event`
//! and `agent/status` listeners.
use super::output::Output;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentStatus, SessionEvent};
use crate::plugin_host::registries::commands::{parse_command, Commands};
use crate::plugin_host::registries::llm::{Llm, LlmStream};
use crate::plugin_host::registries::{never, AgentHandle, AgentRef};
use crate::plugin_host::{Context, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

const INTERNAL_ERROR: i64 = -32603;

struct Init {
    cwd: String,
    provider: String,
    model: String,
}

/// The server service: configuration and live state.
pub(crate) struct SdkServer {
    ctx: Context,
    out: Output,
    init: Mutex<Option<Arc<Init>>>,
    sessions: tokio::sync::Mutex<HashMap<String, Arc<Agent>>>,
    shutting_down: Mutex<bool>,
}

struct Opaque;
impl ServiceBridge for Opaque {}

pub(crate) struct SdkServerPlugin;

impl Plugin for SdkServerPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-sdk-jsonrpc-server"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents", "llm"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let out = Output::stdout();
        let server = Arc::new(SdkServer {
            ctx: ctx.clone(),
            out: out.clone(),
            init: Mutex::default(),
            sessions: tokio::sync::Mutex::default(),
            shutting_down: Mutex::new(false),
        });
        ctx.provide("sdkServer", server, Some(Arc::new(Opaque)))?;
        let events = out.clone();
        ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            events.notify(
                "session.event",
                json!({"sessionId": agent.id(), "event": event}),
            );
        }))?;
        ctx.on::<AgentStatus>(Arc::new(move |agent: &AgentRef, status: &str| {
            out.notify(
                "session.status",
                json!({"sessionId": agent.id(), "status": status}),
            );
        }))?;
        Ok(())
    }
}

fn param<'a>(params: &'a Value, key: &str) -> Result<&'a str, String> {
    params[key]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("{key} must be a non-empty string"))
}

impl SdkServer {
    fn agents(&self) -> Result<Arc<Agents>, String> {
        self.ctx
            .get::<Agents>("agents")
            .ok_or_else(|| "the agents service is unavailable".to_owned())
    }

    fn init(&self) -> Result<Arc<Init>, String> {
        self.init
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "SDK server is not initialized".to_owned())
    }

    fn live(&self) -> Result<(), String> {
        if *self.shutting_down.lock().unwrap() {
            return Err("SDK server is shutting down".into());
        }
        Ok(())
    }

    async fn session(&self, id: &str) -> Result<Arc<Agent>, String> {
        self.live()?;
        let init = self.init()?;
        let mut sessions = self.sessions.lock().await;
        if let Some(agent) = sessions.get(id) {
            return Ok(agent.clone());
        }
        let agent = self
            .agents()?
            .create(id, &init.cwd, &init.provider, &init.model)
            .await?;
        sessions.insert(id.to_owned(), agent.clone());
        Ok(agent)
    }

    fn initialize(&self, params: &Value) -> Result<Value, String> {
        let cwd = param(params, "cwd")?;
        let provider = param(params, "provider")?.to_owned();
        let model = param(params, "model")?.to_owned();
        let llm = self
            .ctx
            .get::<Llm>("llm")
            .ok_or("the llm service is unavailable")?;
        if !llm.has_provider(&provider) && !self.ctx.handles::<LlmStream>() {
            return Err(format!("no adapter registered for provider \"{provider}\""));
        }
        let cwd = std::fs::canonicalize(cwd)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|_| cwd.to_owned());
        *self.init.lock().unwrap() = Some(Arc::new(Init {
            cwd,
            provider,
            model,
        }));
        Ok(json!({"serverInfo": {"name": "deepseek-harness-sdk-runtime", "version": "0.0.1"}}))
    }

    async fn prompt(&self, params: &Value) -> Result<Value, String> {
        self.init()?;
        let session = param(params, "sessionId")?;
        if !params["timeZone"].is_null() && !params["timeZone"].is_string() {
            return Err("session/prompt timeZone must be a string".into());
        }
        let agent = self.session(session).await?;
        let mut source = json!({"kind": "user"});
        if let Some(zone) = params["timeZone"].as_str() {
            source["clientTimeZone"] = zone.into();
        }
        let id = crate::plugins::new_id();
        let message =
            json!({"content": params["contentBlocks"], "source": source, "role": "user", "id": id});
        agent.followup(message)?;
        Ok(json!({"messageId": id}))
    }

    async fn query(&self, params: &Value) -> Result<Value, String> {
        const USAGE: &str =
            "session/query requires a non-empty sessionId and contentBlocks, with an optional timeZone";
        self.init()?;
        self.live()?;
        let keys_ok = params.as_object().is_some_and(|map| {
            map.keys()
                .all(|key| matches!(key.as_str(), "sessionId" | "contentBlocks" | "timeZone"))
        });
        let session = params["sessionId"].as_str().filter(|id| !id.is_empty());
        let Some(session) = session.filter(|_| keys_ok) else {
            return Err(USAGE.into());
        };
        if !params["timeZone"].is_null() && !params["timeZone"].is_string() {
            return Err("session/query timeZone must be a string".into());
        }
        let text = params["contentBlocks"]
            .as_array()
            .and_then(|blocks| blocks.iter().find(|block| block["type"] == "text"))
            .and_then(|block| block["text"].as_str());
        if let (Some(text), Some(commands)) = (text, self.ctx.get::<Commands>("commands")) {
            let line = text.trim();
            if line.starts_with('/') {
                let agent = self.session(session).await?;
                let known =
                    parse_command(line).is_some_and(|(name, _)| commands.find(&name).is_some());
                if known {
                    let handle: AgentRef = agent.clone();
                    let execution = commands
                        .execute(&handle, line, Vec::new(), never())
                        .await?
                        .ok_or("The selected command is unavailable in this SDK profile")?;
                    return Ok(json!({"kind": "command", "execution": execution.to_json()}));
                }
            }
        }
        let receipt = self.prompt(params).await?;
        Ok(json!({"kind": "prompt", "messageId": receipt["messageId"]}))
    }

    async fn resume(&self, params: &Value) -> Result<Value, String> {
        let init = self.init()?;
        self.live()?;
        let session = params["sessionId"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("session/resume requires a non-empty sessionId string")?;
        let mut sessions = self.sessions.lock().await;
        if sessions.contains_key(session) {
            return Err(format!("SDK session is already open or opening: {session}"));
        }
        let agent = self
            .agents()?
            .resume(session, &init.provider, &init.model)
            .await?;
        sessions.insert(session.to_owned(), agent);
        Ok(json!({}))
    }

    async fn wait(&self, params: &Value) -> Result<Value, String> {
        self.init()?;
        let session = params["sessionId"]
            .as_str()
            .ok_or("session/wait requires a sessionId string")?;
        let agent = self
            .sessions
            .lock()
            .await
            .get(session)
            .cloned()
            .ok_or_else(|| format!("unknown SDK session: {session}"))?;
        // Idle across a check: a loop that restarted while we woke waits again.
        loop {
            agent.when_idle().await;
            let pending = agent
                .session()
                .inbox()
                .map(|inbox| inbox.has_pending())
                .unwrap_or(false);
            if !pending {
                return Ok(json!({}));
            }
            tokio::task::yield_now().await;
        }
    }

    async fn working_directory(&self, params: &Value) -> Result<Value, String> {
        let session = params["sessionId"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("working-directory requests require a non-empty sessionId")?;
        let agent = self.session(session).await?;
        let cwd = match self
            .ctx
            .get::<crate::plugins::interim::WorkingDirectory>("workingDirectory")
        {
            Some(service) => service.get(agent.as_ref()),
            None => agent.cwd(),
        };
        Ok(json!({"cwd": cwd}))
    }

    /// Abort and dispose owned agents, then release persistence.
    async fn shutdown(&self) -> Result<Value, String> {
        *self.shutting_down.lock().unwrap() = true;
        self.sessions.lock().await.clear();
        match self.ctx.get::<Agents>("agents") {
            Some(agents) => agents.dispose_all().await?,
            None => {}
        }
        Ok(json!({}))
    }

    async fn handle(&self, method: &str, params: &Value) -> Result<Value, String> {
        match method {
            "initialize" => self.initialize(params),
            "session/prompt" => self.prompt(params).await,
            "session/query" => self.query(params).await,
            "session/resume" => self.resume(params).await,
            "session/wait" => self.wait(params).await,
            "session/working-directory/get" => self.working_directory(params).await,
            "session/working-directory/set" => {
                Err("session/working-directory/set is not available in the Rust runtime yet".into())
            }
            "shutdown" => self.shutdown().await,
            other => Err(format!(
                "unknown DeepSeek Harness SDK runtime method: {other}"
            )),
        }
    }

    fn respond(&self, id: &Value, result: Result<Value, String>) {
        match result {
            Ok(value) => self.out.result(id, value),
            Err(message) => self.out.error(id, INTERNAL_ERROR, &message),
        }
    }

    /// Serve stdin until `shutdown` completes or input ends.
    pub async fn serve(self: Arc<Self>) -> Result<(), String> {
        let (lines, mut input) = mpsc::unbounded_channel::<String>();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                if lines.send(line).is_err() {
                    break;
                }
            }
        });
        let (done, mut finished) = mpsc::unbounded_channel::<()>();
        let mut requests = tokio::task::JoinSet::new();
        loop {
            let line = tokio::select! {
                line = input.recv() => line,
                _ = finished.recv() => break,
            };
            let Some(line) = line else { break };
            // Malformed lines and frames without a method (responses to
            // requests this peer never sent) are ignored.
            let Ok(frame) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let Some(method) = frame["method"].as_str().map(str::to_owned) else {
                continue;
            };
            let id = frame.get("id").cloned();
            let params = frame.get("params").cloned().unwrap_or(Value::Null);
            let server = self.clone();
            let done = done.clone();
            requests.spawn(async move {
                let result = server.handle(&method, &params).await;
                if let Some(id) = &id {
                    server.respond(id, result);
                }
                if method == "shutdown" {
                    let _ = done.send(());
                }
            });
            // Reap finished requests so the set stays bounded by in-flight work.
            while requests.try_join_next().is_some() {}
        }
        // End of input or `shutdown`: requests already read still answer.
        while requests.join_next().await.is_some() {}
        if !*self.shutting_down.lock().unwrap() {
            self.shutdown().await?;
        }
        Ok(())
    }
}
