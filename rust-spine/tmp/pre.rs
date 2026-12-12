//! `@deepseek-ai/dsh-agent` and `@deepseek-ai/dsh-agent-loop`: the `agents`
//! service and the turn loop of each agent.
//!
//! The loop runs on the reused durable pieces: `agent_inbox_driver` owns
//! turn and step boundaries over the inbox, `BufferedSessionEvents` owns
//! sequence assignment, system-prompt admission and the request header and
//! context (`step_request::plan`), and `runtime_context::Projection` decides
//! when a runtime-context snapshot is due. Every step reads the live
//! registries: the system prompt and runtime contexts from `systemPrompt`,
//! the tool definitions from `tools`, the model route from `llm`, and the
//! `agent/pre-step`, `agent/turn-stopping` and `llm/stream` listeners.
use super::session_persistence_jsonl::SessionPersistence;
use super::FnPlugin;
use crate::agent_inbox_driver::{self, ClaimedStep, StepAdmission, StepProgress};
use crate::assistant_attempt::AttemptFailure;
use crate::deepseek_messages::{ProviderFailure, ToolDefinition};
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::agents::{
    pre_step_chain, AgentCreated, AgentDisposed, AgentError, AgentInboxClaimed,
    AgentInboxDiscarded, AgentInboxInserted, AgentPreStep, AgentStatus, AgentTurnStopping, PreStep,
    PreStepDecision, PreStepNext, SessionEvent,
};
use crate::plugin_host::registries::llm::{GenerateOptions, Llm};
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::{aborted, AgentHandle, AgentRef, AgentStatusKind};
use crate::plugin_host::{Context, ServiceBridge};
use crate::request_history::ToolUpdateMode;
use crate::session_files::Header;
use crate::session_history::Fields;
use crate::session_inbox::{InboxMessage, InboxTarget};
use crate::sqlite_sessions::{BufferedSessionEvents, SessionEventInput, SessionSurfaceOperation};
use crate::wire::{WireNumber, WireText};
use crate::wire_records::port_call_config_36dc490ab4d6::{
    T_LlmCallConfig, T_LlmCallConfigAdapterDefaults,
};
use serde_json::{json, value::to_raw_value, Map, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

fn settlement(error: impl std::fmt::Display) -> AttemptFailure {
    AttemptFailure::Settlement(error.to_string())
}

fn inbox_message(value: &Value) -> Result<InboxMessage, String> {
    InboxMessage::from_json(to_raw_value(value).map_err(|error| error.to_string())?)
}

pub struct Agent {
    me: Weak<Agent>,
    ctx: Context,
    id: String,
    header: Value,
    cwd: String,
    session: Arc<BufferedSessionEvents>,
    observed: Mutex<Observed>,
    selection: Mutex<(String, String)>,
    request: Mutex<crate::step_request::RequestState>,
    projection: Mutex<crate::runtime_context::Projection>,
    running: Mutex<bool>,
    idle: watch::Sender<bool>,
    shutdown: watch::Sender<bool>,
    caller: watch::Sender<bool>,
}

impl Agent {
    fn handle(&self) -> AgentRef {
        self.me.upgrade().expect("live agent") as AgentRef
    }

    pub fn session(&self) -> &Arc<BufferedSessionEvents> {
        &self.session
    }

    /// Read newly committed rows into the event mirror, the runtime-context
    /// projection and the inbox mirror, queueing their notifications.
    /// Reads call this alone; [`Agent::pump`] also delivers.
    fn sync(&self) {
        let rows = match self.session.logical_events() {
            Ok(rows) => rows,
            Err(error) => return self.ctx.warn(format!("session {}: {error}", self.id)),
        };
        let mut observed = self.observed.lock().unwrap();
        let fresh: Vec<String> = rows.get(observed.rows..).unwrap_or_default().to_vec();
        observed.rows = rows.len();
        for text in fresh {
            let Ok(event) = serde_json::from_str::<Value>(&text) else {
                self.ctx
                    .warn(format!("session {}: unreadable event row", self.id));
                continue;
            };
            if event["type"] == "session" {
                continue;
            }
            let seq = event["seq"].as_u64().unwrap_or_default() as usize;
            if seq != observed.events.len() {
                self.ctx.warn(format!(
                    "session {}: event seq {seq} does not follow {}",
                    self.id,
                    observed.events.len()
                ));
            }
            if let Ok(row) = serde_json::from_str::<Fields>(&text) {
                let sources: Option<Vec<usize>> = event["sourceEventSeqs"].as_array().map(|seqs| {
                    seqs.iter()
                        .filter_map(Value::as_u64)
                        .map(|seq| seq as usize)
                        .collect()
                });
                self.projection.lock().unwrap().observe(
                    seq,
                    event["type"].as_str().unwrap_or_default(),
                    &row,
                    sources.as_deref(),
                );
            }
            let event = Arc::new(event);
            observed.fold(&event);
            observed.events.push(event);
        }
    }

    /// Mark everything read so far as delivered (events of agent creation
    /// and of a restored log are not notified).
    fn sync_silently(&self) {
        self.sync();
        let mut observed = self.observed.lock().unwrap();
        observed.pending.clear();
    }

    /// Observe new rows and deliver their notifications in log order:
    /// `session/event`, then the inbox events each splice implies.
    pub fn pump(&self) {
        self.sync();
        let pending = std::mem::take(&mut self.observed.lock().unwrap().pending);
        if pending.is_empty() {
            return;
        }
        let agent = self.handle();
        for notice in pending {
            match notice {
                Notice::Event(event) => {
                    for listener in self.ctx.listeners::<SessionEvent>() {
                        listener(&agent, &event);
                    }
                }
                Notice::Inserted(message) => {
                    for listener in self.ctx.listeners::<AgentInboxInserted>() {
                        listener(&agent, &message);
                    }
                }
                Notice::Claimed(message, turn) => {
                    for listener in self.ctx.listeners::<AgentInboxClaimed>() {
                        listener(&agent, &message, turn);
                    }
                }
                Notice::Discarded(message) => {
                    for listener in self.ctx.listeners::<AgentInboxDiscarded>() {
                        listener(&agent, &message);
                    }
                }
            }
        }
    }

    fn report_error(&self, turn: u64, step: u64, failure: &AttemptFailure) {
        if *self.shutdown.borrow() || *self.caller.borrow() {
            return;
        }
        let agent = self.handle();
        let text = failure.to_string();
        for listener in self.ctx.listeners::<AgentError>() {
            listener(&agent, turn, step, &text);
        }
    }

    fn set_status(&self, status: &str) {
        let agent = self.handle();
        for listener in self.ctx.listeners::<AgentStatus>() {
            listener(&agent, status);
        }
    }

    /// Queue a user message for the next turn and run the loop (`agent.followup`).
    pub fn followup(&self, message: Value) -> Result<(), String> {
        self.session
            .append_inbox(InboxTarget::NextTurn, inbox_message(&message)?)?;
        self.pump();
        self.wake();
        Ok(())
    }

    /// Start the loop unless it is running.
    pub fn wake(&self) {
        {
            let mut running = self.running.lock().unwrap();
            if *running || *self.shutdown.borrow() {
                return;
            }
            *running = true;
        }
        self.idle.send_replace(false);
        self.set_status("running");
        let agent = self.me.upgrade().expect("live agent");
        tokio::spawn(async move { agent.drive().await });
    }

    /// Resolve once the loop is idle.
    pub async fn when_idle(&self) {
        let mut idle = self.idle.subscribe();
        let _ = idle.wait_for(|idle| *idle).await;
    }

    /// Abort owned work, wait for the loop, and release the Session writer.
    pub async fn dispose(&self, persistence: &SessionPersistence) -> Result<(), String> {
        self.shutdown.send_replace(true);
        self.when_idle().await;
        self.pump();
        persistence.dispose(&self.session).await
    }

    async fn drive(self: Arc<Self>) {
        loop {
            let prepare = {
                let agent = self.clone();
                move |claimed: ClaimedStep| {
                    let agent = agent.clone();
                    async move {
                        let (turn, step) = (claimed.turn, claimed.step);
                        let result = agent.clone().prepare(claimed).await;
                        if let Err(failure) = &result {
                            agent.report_error(turn, step, failure);
                        }
                        result
                    }
                }
            };
            let run = {
                let agent = self.clone();
                move |turn: u64, step: u64| {
                    let agent = agent.clone();
                    async move {
                        let result = agent.clone().run_step(turn, step).await;
                        if let Err(failure) = &result {
                            agent.report_error(turn, step, failure);
                        }
                        result
                    }
                }
            };
            let stopping = {
                let agent = self.clone();
                move |turn: u64| {
                    let agent = agent.clone();
                    async move {
                        let result = agent.clone().turn_stopping(turn).await;
                        if let Err(failure) = &result {
                            agent.report_error(turn, 0, failure);
                        }
                        result
                    }
                }
            };
            let result = agent_inbox_driver::drive_with_stopping(
                &self.session,
                self.shutdown.subscribe(),
                Some(self.caller.subscribe()),
                prepare,
                run,
                stopping,
            )
            .await;
            self.pump();
            if let Err(error) = result {
                self.ctx.warn(format!("session {}: {error}", self.id));
            }
            if let Err(error) = self.session.flush(None).await {
                self.ctx.warn(format!("session {}: {error}", self.id));
            }
            let mut running = self.running.lock().unwrap();
            let pending = self
                .session
                .inbox()
                .map(|inbox| inbox.has_pending())
                .unwrap_or(false);
            if pending && !*self.shutdown.borrow() {
                continue;
            }
            *running = false;
            break;
        }
        self.set_status("idle");
        self.idle.send_replace(true);
    }

    fn assemble_context(&self) -> AssembleContext {
        let (provider, model) = self.selection.lock().unwrap().clone();
        AssembleContext {
            agent: Some(self.handle()),
            provider,
            model,
        }
    }

    async fn prepare(
        self: Arc<Self>,
        claimed: ClaimedStep,
    ) -> Result<StepAdmission, AttemptFailure> {
        self.pump();
        let messages = claimed
            .messages
            .iter()
            .map(|message| serde_json::from_str::<Value>(message.json().get()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(settlement)?;
        let context = self.assemble_context();
        let assembly = match self.ctx.get::<SystemPrompt>("systemPrompt") {
            Some(prompt) => Some(prompt.assemble(&context).map_err(settlement)?),
            None => None,
        };
        let input = Arc::new(PreStep {
            agent: self.handle(),
            turn: claimed.turn,
            step: claimed.step,
            messages,
            provider: context.provider.clone(),
            model: context.model.clone(),
            signal: self.caller.subscribe(),
        });
        let contexts: Vec<(String, String)> = assembly
            .as_ref()
            .map(|assembly| {
                assembly
                    .contexts
                    .iter()
                    .map(|c| (c.name.clone(), c.text.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let default_input = input.clone();
        let agent = self.clone();
        // The innermost step admits the claimed messages and, when it
        // changed, the runtime-context snapshot after them.
        let inner: PreStepNext = Box::new(move || {
            Box::pin(async move {
                let mut messages = default_input.messages.clone();
                if let Some(snapshot) = agent.runtime_context(&contexts)? {
                    messages.push(snapshot);
                }
                Ok(PreStepDecision::Enter { messages })
            })
        });
        let decision = pre_step_chain(self.ctx.listeners::<AgentPreStep>(), input, inner)
            .await
            .map_err(settlement)?;
        self.pump();
        let PreStepDecision::Enter { messages } = decision else {
            return Ok(StepAdmission::Blocked);
        };
        let messages = messages
            .iter()
            .map(inbox_message)
            .collect::<Result<Vec<_>, _>>()
            .map_err(settlement)?;
        let system_prompt = assembly.map(|assembly| {
            crate::system_prompt::Presentation::from_sections(
                assembly
                    .sections
                    .into_iter()
                    .map(|section| (section.name, section.order, section.text)),
            )
        });
        Ok(StepAdmission::Enter {
            messages,
            system_prompt,
        })
    }

    /// The runtime-context user message, when the snapshot changed.
    fn runtime_context(&self, contexts: &[(String, String)]) -> Result<Option<Value>, String> {
        let sections = contexts
            .iter()
            .map(|(name, text)| crate::runtime_context::Section::new(name, text))
            .collect();
        let Some(input) = self.projection.lock().unwrap().project(sections)? else {
            return Ok(None);
        };
        serde_json::from_str(input.data.get())
            .map(Some)
            .map_err(|error| error.to_string())
    }

    async fn run_step(
        self: Arc<Self>,
        turn: u64,
        step: u64,
    ) -> Result<StepProgress, AttemptFailure> {
        self.pump();
        let (provider, model) = self.selection.lock().unwrap().clone();
        let llm = self
            .ctx
            .get::<Llm>("llm")
            .ok_or_else(|| settlement("the llm service is unavailable"))?;
        let definitions = self
            .ctx
            .get::<Tools>("tools")
            .map(|tools| tools.definitions())
            .unwrap_or_default();
        let info = llm.model_info(&provider, &model).unwrap_or_default();
        // Typed request snapshot for `request/header` and `request/context`.
        let names: Vec<WireText> = definitions
            .iter()
            .map(|tool| tool.name.as_str().into())
            .collect();
        let descriptions: Vec<WireText> = definitions
            .iter()
            .map(|tool| tool.description.as_str().into())
            .collect();
        let parameters = definitions
            .iter()
            .map(|tool| to_raw_value(&tool.parameters))
            .collect::<Result<Vec<_>, _>>()
            .map_err(settlement)?;
        let tool_definitions: Vec<ToolDefinition<'_>> = definitions
            .iter()
            .enumerate()
            .map(|(index, tool)| ToolDefinition {
                name: &names[index],
                description: &descriptions[index],
                parameters: &parameters[index],
                defer_loading: tool.defer_loading,
            })
            .collect();
        let config: T_LlmCallConfig =
            serde_json::from_value(json!({"provider": provider, "model": model}))
                .map_err(settlement)?;
        let defaults: T_LlmCallConfigAdapterDefaults =
            serde_json::from_value(if info.defaults.is_object() {
                info.defaults.clone()
            } else {
                json!({})
            })
            .map_err(settlement)?;
        let resolved = crate::step_request::ResolvedStepRequest {
            config: &config,
            defaults: &defaults,
            tools: &tool_definitions,
            context_window: info
                .context_window
                .and_then(|window| WireNumber::from_finite(window as f64)),
            system_updates_in_history: info.system_updates_in_history,
            tool_update: match info.tool_update.as_deref() {
                Some("in-history") => ToolUpdateMode::InHistory,
                Some("addition-only") => ToolUpdateMode::AdditionOnly,
                _ => ToolUpdateMode::Unsupported,
            },
            starts_series: false,
        };
        let history = {
            let mut state = *self.request.lock().unwrap();
            let history = self
                .session
                .record_step_request(
                    &mut state,
                    (turn, step),
                    &resolved,
                    crate::runtime_context::Context::Disabled,
                )
                .map_err(settlement)?;
            *self.request.lock().unwrap() = state;
            history
        };
        self.pump();
        let messages = history
            .messages()
            .iter()
            .map(|raw| serde_json::from_str::<Value>(raw.get()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(settlement)?;
        let tools: Vec<Value> = definitions.iter().map(|tool| tool.to_json()).collect();
        let mut caller = self.caller.subscribe();
        let mut shutdown = self.shutdown.subscribe();
        let options = GenerateOptions {
            provider: provider.clone(),
            model: model.clone(),
            body: json!({
                "provider": provider,
                "model": model,
                "messages": messages,
                "tools": tools,
                "sessionId": self.id,
            }),
            session_id: self.id.clone(),
            signal: self.caller.subscribe(),
        };
        let mut stream = llm.stream(&self.ctx, options);
        self.pump();
        let mut accumulator = crate::session_generation::AssistantStreamAccumulator::default();
        let mut blocks: BTreeMap<u64, Value> = BTreeMap::new();
        let mut usage = None;
        let mut finish = None;
        loop {
            let next = tokio::select! {
                biased;
                _ = aborted(&mut shutdown) => None,
                _ = aborted(&mut caller) => None,
                next = stream.next() => next,
            };
            self.pump();
            let Some(chunk) = next else { break };
            let raw = to_raw_value(&chunk).map_err(settlement)?;
            accumulator
                .chunk(super::now_ms(), &raw)
                .map_err(settlement)?;
            match chunk["type"].as_str().unwrap_or_default() {
                "block-end" => {
                    blocks.insert(chunk["index"].as_u64().unwrap_or(0), chunk["block"].clone());
                }
                "usage" => usage = Some(chunk["usage"].clone()),
                "finish" => finish = Some(chunk),
                _ => {}
            }
        }
        drop(stream);
        if *self.shutdown.borrow() || *self.caller.borrow() {
            return Err(AttemptFailure::Provider(ProviderFailure::new(
                "ABORTED",
                "Agent turn canceled",
            )));
        }
        let finish =
            finish.unwrap_or_else(|| json!({"type": "finish", "reason": {"kind": "stop"}}));
        let kind = finish["reason"]["kind"]
            .as_str()
            .unwrap_or("stop")
            .to_owned();
        if kind == "error" || kind == "aborted" {
            let failure = &finish["reason"]["failure"];
            return Err(AttemptFailure::Provider(ProviderFailure::new(
                failure["code"].as_str().unwrap_or("UNKNOWN"),
                failure["message"].as_str().unwrap_or("model call failed"),
            )));
        }
        let content: Vec<Value> = blocks.into_values().collect();
        let calls = content_calls(&content);
        let mut source = json!({"kind": "model", "provider": provider, "model": model});
        if let Some(state) = finish.get("replayState") {
            let retained: Vec<Value> = content
                .iter()
                .map(|block| json!({"type": block["type"]}))
                .collect();
            source["replayState"] = json!({"response": state["response"], "blocks": retained});
        }
        let message = json!({
            "role": "assistant",
            "content": content,
            "source": source,
            "id": super::new_id(),
        });
        let mut data = Map::new();
        data.insert("turn".into(), turn.into());
        data.insert("step".into(), step.into());
        data.insert("message".into(), message);
        if let Some(usage) = usage {
            data.insert("usage".into(), usage);
        }
        data.insert(
            "stream".into(),
            serde_json::to_value(accumulator.serialize().map_err(settlement)?)
                .map_err(settlement)?,
        );
        self.append("assistant/message", Value::Object(data), None, true)
            .map_err(settlement)?;
        if kind == "max-tokens" {
            return Ok(StepProgress::MaxTokens);
        }
        if calls.is_empty() {
            return Ok(StepProgress::Completed);
        }
        let tools = self
            .ctx
            .get::<Tools>("tools")
            .ok_or_else(|| settlement("the tools service is unavailable"))?;
        let signal = self.caller.subscribe();
        tools
            .execute(&self.handle(), turn, step, &calls, &signal)
            .await
            .map_err(settlement)?;
        Ok(StepProgress::Continue)
    }

    async fn turn_stopping(self: Arc<Self>, turn: u64) -> Result<(), AttemptFailure> {
        self.pump();
        for listener in self.ctx.listeners::<AgentTurnStopping>() {
            let result = listener(self.handle(), turn, self.caller.subscribe()).await;
            self.pump();
            result.map_err(settlement)?;
        }
        Ok(())
    }
}

fn content_calls(content: &[Value]) -> Vec<Value> {
    content
        .iter()
        .filter(|block| block["type"] == "tool-call")
        .cloned()
        .collect()
}

impl AgentHandle for Agent {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn header(&self) -> Value {
        self.header.clone()
    }
    fn cwd(&self) -> String {
        self.cwd.clone()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(
        &self,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<u64, String> {
        let input = SessionEventInput {
            event_type: kind.into(),
            data: to_raw_value(&data).map_err(|error| error.to_string())?,
            source_event_seqs,
            surface_op: surface_append.then_some(SessionSurfaceOperation::Append),
        };
        let committed = self.session.append(vec![input])?;
        let seq = committed
            .first()
            .and_then(|raw| serde_json::from_str::<Value>(raw.get()).ok())
            .and_then(|event| event["seq"].as_u64())
            .ok_or("appended event has no sequence")?;
        self.pump();
        Ok(seq)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        let history = self.session.request_history(ToolUpdateMode::InHistory)?;
        history
            .messages()
            .iter()
            .map(|raw| {
                serde_json::from_str(raw.get())
                    .map_err(|error: serde_json::Error| error.to_string())
            })
            .collect()
    }
    fn inject(&self, message: Value) -> Result<(), String> {
        self.session
            .append_inbox(InboxTarget::NextStep, inbox_message(&message)?)?;
        self.pump();
        Ok(())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.sync();
        self.observed
            .lock()
            .unwrap()
            .events
            .get(seq as usize)
            .cloned()
    }
    fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
        self.sync();
        let observed = self.observed.lock().unwrap();
        let end = to.map_or(observed.events.len(), |to| {
            (to as usize).min(observed.events.len())
        });
        observed
            .events
            .get(from as usize..end)
            .unwrap_or_default()
            .to_vec()
    }
    fn status(&self) -> AgentStatusKind {
        if *self.running.lock().unwrap() {
            AgentStatusKind::Running
        } else {
            AgentStatusKind::Idle
        }
    }
}

/// A notification read from the log, delivered by [`Agent::pump`].
enum Notice {
    Event(Arc<Value>),
    Inserted(Value),
    Claimed(Value, u64),
    Discarded(Value),
}

/// The agent's view of its committed log: every event by seq, the pending
/// lists replayed from `agent/inbox/spliced`, and undelivered notices.
#[derive(Default)]
struct Observed {
    /// Logical rows read, the header included.
    rows: usize,
    events: Vec<Arc<Value>>,
    next_step: Vec<Value>,
    next_turn: Vec<Value>,
    open_turn: u64,
    pending: Vec<Notice>,
}

impl Observed {
    /// Advance the inbox mirror by one event and queue its notices
    /// (packages/core/agent-loop/src/inbox.ts `mutate` and `claim`).
    fn fold(&mut self, event: &Arc<Value>) {
        self.pending.push(Notice::Event(event.clone()));
        match event["type"].as_str() {
            Some("turn/start") => {
                self.open_turn = event["data"]["turn"].as_u64().unwrap_or_default()
            }
            Some("agent/inbox/spliced") => {
                let data = &event["data"];
                let queue = if data["target"] == "next-step" {
                    &mut self.next_step
                } else {
                    &mut self.next_turn
                };
                let start = (data["start"].as_u64().unwrap_or_default() as usize).min(queue.len());
                let count = (data["removedCount"].as_u64().unwrap_or_default() as usize)
                    .min(queue.len() - start);
                let inserted: Vec<Value> = data["inserted"].as_array().cloned().unwrap_or_default();
                let removed: Vec<Value> = queue
                    .splice(start..start + count, inserted.clone())
                    .collect();
                if data["outcome"] == "canceled" {
                    self.pending
                        .extend(removed.into_iter().map(Notice::Discarded));
                } else {
                    let turn = self.open_turn;
                    self.pending.extend(
                        removed
                            .into_iter()
                            .map(|message| Notice::Claimed(message, turn)),
                    );
                }
                self.pending
                    .extend(inserted.into_iter().map(Notice::Inserted));
            }
            _ => {}
        }
    }
}

/// The `agents` service: live agents by id.
pub struct Agents {
    ctx: Context,
    persistence: Arc<SessionPersistence>,
    agents: Mutex<Vec<Arc<Agent>>>,
}

impl Agents {
    pub fn get(&self, id: &str) -> Option<Arc<Agent>> {
        self.agents
            .lock()
            .unwrap()
            .iter()
            .find(|agent| agent.id == id)
            .cloned()
    }

    fn adopt(
        &self,
        header: &Header,
        session: Arc<BufferedSessionEvents>,
        provider: &str,
        model: &str,
    ) -> Arc<Agent> {
        let mut header_json = serde_json::to_value(header).unwrap_or(Value::Null);
        if let Value::Object(map) = &mut header_json {
            let mut ordered = Map::new();
            ordered.insert("type".into(), "session".into());
            ordered.extend(std::mem::take(map));
            *map = ordered;
        }
        let request = session.request_state().unwrap_or_default();
        let agent = Arc::new_cyclic(|me| Agent {
            me: me.clone(),
            ctx: self.ctx.clone(),
            id: String::from_utf16_lossy(&header.id.0),
            header: header_json,
            cwd: header
                .cwd
                .as_ref()
                .map(|cwd| String::from_utf16_lossy(&cwd.0))
                .unwrap_or_default(),
            session,
            observed: Mutex::default(),
            selection: Mutex::new((provider.to_owned(), model.to_owned())),
            request: Mutex::new(request),
            projection: Mutex::default(),
            running: Mutex::new(false),
            idle: watch::channel(true).0,
            shutdown: watch::channel(false).0,
            caller: watch::channel(false).0,
        });
        self.agents.lock().unwrap().push(agent.clone());
        agent
    }

    /// Create an agent over a new Session (`agents.create`). Events its
    /// `agent/created` listeners append precede any `session/event` delivery.
    pub async fn create(
        &self,
        id: &str,
        cwd: &str,
        provider: &str,
        model: &str,
    ) -> Result<Arc<Agent>, String> {
        if self.get(id).is_some() {
            return Err(format!("agent for session \"{id}\" already exists"));
        }
        let header = Header {
            version: crate::session_files::CURRENT,
            stored_version: crate::session_files::CURRENT,
            id: id.into(),
            created_at: super::now_ms() as u64,
            cwd: Some(cwd.into()),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let session = self.persistence.create(&header)?;
        let agent = self.adopt(&header, session, provider, model);
        for listener in self.ctx.listeners::<AgentCreated>() {
            listener(agent.handle()).await?;
        }
        agent.sync_silently();
        Ok(agent)
    }

    /// Restore a stored Session (`agents.resume`), repairing an interrupted turn on the next run.
    pub async fn resume(
        &self,
        id: &str,
        provider: &str,
        model: &str,
    ) -> Result<Arc<Agent>, String> {
        if self.get(id).is_some() {
            return Err(format!("SDK session is already open or opening: {id}"));
        }
        let header = self
            .persistence
            .store
            .header_for_id(&id.into())?
            .ok_or_else(|| format!("session \"{id}\" was not found"))?;
        let session = self.persistence.open(id)?;
        let agent = self.adopt(&header, session, provider, model);
        agent.sync_silently();
        Ok(agent)
    }

    /// Dispose every agent: abort owned work, wait for each loop, close writers.
    pub async fn dispose_all(&self) -> Result<(), String> {
        let agents: Vec<Arc<Agent>> = std::mem::take(&mut *self.agents.lock().unwrap());
        let mut errors = Vec::new();
        for agent in agents {
            if let Err(error) = agent.dispose(&self.persistence).await {
                errors.push(error);
            }
            let handle = agent.handle();
            for listener in self.ctx.listeners::<AgentDisposed>() {
                listener(&handle);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
}

/// Resolve a JavaScript agent argument (`{ id }`) to the live agent.
pub(crate) fn agent_arg(ctx: &Context, value: Option<&Value>) -> Result<AgentRef, String> {
    let id = value
        .and_then(|value| value.get("id").or(Some(value)))
        .and_then(Value::as_str)
        .ok_or("expected an agent argument")?;
    let agents = ctx
        .get::<Agents>("agents")
        .ok_or("the agents service is unavailable")?;
    let agent = agents
        .get(id)
        .ok_or_else(|| format!("unknown agent {id}"))?;
    Ok(agent.handle())
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn agent(ctx: &Context, _config: Value) -> Result<(), String> {
    let persistence = ctx
        .get::<SessionPersistence>("sessionPersistence")
        .ok_or("the sessionPersistence service is unavailable")?;
    let agents = Arc::new(Agents {
        ctx: ctx.clone(),
        persistence,
        agents: Mutex::default(),
    });
    ctx.provide("agents", agents, Some(Arc::new(Opaque)))?;
    Ok(())
}

fn agent_loop(_ctx: &Context, _config: Value) -> Result<(), String> {
    // The loop runs inside each agent of the `agents` service.
    Ok(())
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-agent" => Some(Arc::new(FnPlugin {
            name: "@deepseek-ai/dsh-agent",
            inject: &["sessionPersistence", "llm"],
            apply: agent,
        })),
        "@deepseek-ai/dsh-agent-loop" => Some(Arc::new(FnPlugin {
            name: "@deepseek-ai/dsh-agent-loop",
            inject: &["agents"],
            apply: agent_loop,
        })),
        _ => None,
    }
}
