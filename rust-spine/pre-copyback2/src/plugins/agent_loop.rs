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
//! `agent/pre-step`, `agent/request-error`, `agent/turn-stopping` and
//! `llm/stream` listeners.
//!
//! Each agent owns a child fiber whose receiver is its Session id: listeners
//! registered through `agent.context()` hear only that agent and unload with
//! it, and every dispatch about an agent is receiver-filtered. The
//! `dsh-agent-loop` row installs the loop factory as its owned effect; with
//! it unloaded, agents cannot be created and the live ones are disposed.
//!
//! Observation: every committed row enters the agent's event mirror once, in
//! order, read incrementally from the Session (`logical_events_from`).
//! Notifications (`session/event`, then the inbox events a splice implies)
//! are delivered from one queue, in log order, with each observer's panic
//! contained. Appending through the agent while its `session/event`
//! observers run is refused, as in the original Session.
use super::session_persistence_jsonl::SessionPersistence;
use crate::agent_inbox_driver::{
    self, CancelCause, CancelReason, ClaimedStep, StepAdmission, StepProgress,
};
use crate::assistant_attempt::AttemptFailure;
use crate::deepseek_messages::{ProviderFailure, ToolDefinition};
use crate::plugin_host::context::Scope;
use crate::plugin_host::events::{waterfall, Next};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{
    pre_step_chain, AgentCreated, AgentDisposed, AgentError, AgentInboxClaimed,
    AgentInboxDiscarded, AgentInboxInserted, AgentPreStep, AgentRequestError, AgentStatus,
    AgentTurnStopping, PreStep, PreStepDecision, PreStepNext, RequestError, RequestErrorAction,
    SessionEvent, SessionStartSource,
};
use crate::plugin_host::registries::llm::{GenerateOptions, Llm};
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{aborted, AgentHandle, AgentRef, AgentStatusKind};
use crate::plugin_host::{Context, Event, ServiceBridge};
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
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

fn settlement(error: impl std::fmt::Display) -> AttemptFailure {
    AttemptFailure::Settlement(error.to_string())
}

fn canceled() -> AttemptFailure {
    AttemptFailure::Provider(ProviderFailure::new("ABORTED", "Agent turn canceled"))
}

fn inbox_message(value: &Value) -> Result<InboxMessage, String> {
    InboxMessage::from_json(to_raw_value(value).map_err(|error| error.to_string())?)
}

/// Run one observer with its panic contained and reported.
fn contained(ctx: &Context, what: &str, call: impl FnOnce()) {
    if catch_unwind(AssertUnwindSafe(call)).is_err() {
        ctx.warn(format!("{what} listener panicked"));
    }
}

pub struct Agent {
    me: Weak<Agent>,
    /// The `agents` service context.
    ctx: Context,
    /// This agent's own fiber: receiver-scoped listeners and effects.
    scope: Context,
    id: String,
    header: Value,
    source: Mutex<SessionStartSource>,
    session: Arc<BufferedSessionEvents>,
    observed: Mutex<Observed>,
    selection: Mutex<(String, String)>,
    request: Mutex<crate::step_request::RequestState>,
    projection: Mutex<crate::runtime_context::Projection>,
    running: Mutex<bool>,
    idle: watch::Sender<bool>,
    shutdown: watch::Sender<bool>,
    /// The current run's cancel signal; reset when a run starts.
    caller: watch::Sender<bool>,
    cancel_reason: CancelReason,
}

impl Agent {
    fn handle(&self) -> AgentRef {
        self.me.upgrade().expect("live agent") as AgentRef
    }

    pub fn session(&self) -> &Arc<BufferedSessionEvents> {
        &self.session
    }

    /// Listeners of `E` for this agent (the receiver filter).
    fn listeners<E: Event>(&self) -> Vec<Arc<E::Listener>> {
        self.ctx.listeners_for::<E>(&self.id)
    }

    /// The sequence number the next committed event receives, i.e. the
    /// number of committed events (`agent.seq`).
    pub fn seq(&self) -> u64 {
        self.sync();
        self.observed.lock().unwrap().events.len() as u64
    }

    /// Read newly committed rows into the event mirror, the runtime-context
    /// projection and the inbox mirror, queueing their notifications. The
    /// mirror lock is held across the read, so the cursor only advances.
    fn sync(&self) {
        let mut observed = self.observed.lock().unwrap();
        let rows = match self.session.logical_events_from(observed.rows) {
            Ok(rows) => rows,
            Err(error) => return self.ctx.warn(format!("session {}: {error}", self.id)),
        };
        observed.rows += rows.len();
        for text in rows {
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
                let sources: Option<Vec<usize>> =
                    event["sourceEventSeqs"].as_array().map(|seqs| {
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
            if event["type"] == "session/end-seed" && event["data"]["inherited"] == true {
                observed.inherited = seq as u64;
            }
            let event = Arc::new(event);
            observed.fold(&event);
            observed.events.push(event);
        }
    }

    /// Mark everything read so far as delivered (events of announcement and
    /// of a restored log are not notified).
    fn sync_silently(&self) {
        self.sync();
        self.observed.lock().unwrap().pending.clear();
    }

    /// Observe new rows and deliver their notifications in log order. A
    /// nested call (an observer appended) only queues: the outer delivery
    /// loop reaches the new rows after the ones already queued.
    pub fn pump(&self) {
        self.sync();
        {
            let mut observed = self.observed.lock().unwrap();
            if observed.delivering || observed.pending.is_empty() {
                return;
            }
            observed.delivering = true;
        }
        let agent = self.handle();
        loop {
            let notice = {
                let mut observed = self.observed.lock().unwrap();
                match observed.pending.pop_front() {
                    Some(notice) => notice,
                    None => {
                        observed.delivering = false;
                        break;
                    }
                }
            };
            self.deliver(&agent, notice);
            self.sync();
        }
    }

    fn deliver(&self, agent: &AgentRef, notice: Notice) {
        match notice {
            Notice::Event(event) => {
                self.observed.lock().unwrap().publishing = Some(std::thread::current().id());
                for listener in self.listeners::<SessionEvent>() {
                    contained(&self.ctx, SessionEvent::NAME, || listener(agent, &event));
                }
                self.observed.lock().unwrap().publishing = None;
            }
            Notice::Inserted(message) => {
                for listener in self.listeners::<AgentInboxInserted>() {
                    contained(&self.ctx, AgentInboxInserted::NAME, || {
                        listener(agent, &message)
                    });
                }
            }
            Notice::Claimed(message, turn) => {
                for listener in self.listeners::<AgentInboxClaimed>() {
                    contained(&self.ctx, AgentInboxClaimed::NAME, || {
                        listener(agent, &message, turn)
                    });
                }
            }
            Notice::Discarded(message) => {
                for listener in self.listeners::<AgentInboxDiscarded>() {
                    contained(&self.ctx, AgentInboxDiscarded::NAME, || {
                        listener(agent, &message)
                    });
                }
            }
        }
    }

    /// Whether this thread is inside this agent's `session/event`
    /// publication: an append here would reenter it and is refused. Appends
    /// from other threads commit, and the running delivery loop reaches them.
    pub fn publishing_on_current_thread(&self) -> bool {
        self.observed.lock().unwrap().publishing == Some(std::thread::current().id())
    }

    fn cancelled(&self) -> bool {
        *self.shutdown.borrow() || *self.caller.borrow()
    }

    fn report_error(&self, turn: u64, step: u64, failure: &AttemptFailure) {
        if self.cancelled() {
            return;
        }
        let agent = self.handle();
        let text = failure.to_string();
        for listener in self.listeners::<AgentError>() {
            contained(&self.ctx, AgentError::NAME, || {
                listener(&agent, turn, step, &text)
            });
        }
    }

    fn set_status(&self, status: AgentStatusKind) {
        let agent = self.handle();
        for listener in self.listeners::<AgentStatus>() {
            contained(&self.ctx, AgentStatus::NAME, || {
                listener(&agent, status.as_str())
            });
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

    /// Start the loop unless it is running. `running` and `idle` change
    /// together under the `running` lock.
    pub fn wake(&self) {
        {
            let mut running = self.running.lock().unwrap();
            if *running || *self.shutdown.borrow() {
                return;
            }
            *running = true;
            self.idle.send_replace(false);
            self.rearm();
        }
        self.set_status(AgentStatusKind::Running);
        let agent = self.me.upgrade().expect("live agent");
        tokio::spawn(async move { agent.drive().await });
    }

    /// A fresh cancel signal for the next run (call under the `running` lock).
    fn rearm(&self) {
        *self.cancel_reason.lock().unwrap() = None;
        self.caller.send_replace(false);
    }

    /// Cancel admitted work with `cause` (`agent.cancel`); unless
    /// `keep_inbox`, queued input is discarded too. Idle agents only lose
    /// their queue.
    pub fn cancel(&self, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        let cleared = if keep_inbox {
            Ok(())
        } else {
            self.session.clear_inbox()
        };
        self.pump();
        let running = self.running.lock().unwrap();
        if *running {
            *self.cancel_reason.lock().unwrap() = Some(cause);
            self.caller.send_replace(true);
        }
        drop(running);
        cleared
    }

    /// Resolve once the loop is idle.
    pub async fn when_idle(&self) {
        let mut idle = self.idle.subscribe();
        let _ = idle.wait_for(|idle| *idle).await;
    }

    /// Abort owned work, wait for the loop, end the agent's scope (its
    /// asynchronous cleanups awaited) and only then release the Session
    /// writer. The turn's signal fires, so callbacks holding it cannot hold
    /// the loop open.
    pub async fn dispose(&self, persistence: &SessionPersistence) -> Result<(), String> {
        self.shutdown.send_replace(true);
        self.caller.send_replace(true);
        self.when_idle().await;
        self.pump();
        self.scope.fiber().stop_and_settle(&self.scope).await;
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
                Some(self.cancel_reason.clone()),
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
                self.rearm();
                continue;
            }
            *running = false;
            self.idle.send_replace(true);
            break;
        }
        self.set_status(AgentStatusKind::Idle);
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
        let decision = pre_step_chain(self.listeners::<AgentPreStep>(), input, inner)
            .await
            .map_err(settlement)?;
        self.pump();
        if self.cancelled() {
            return Err(canceled());
        }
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

    fn append_attempt(&self, turn: u64, step: u64, attempt: &mut Attempt) -> Result<(), String> {
        let stream = attempt.records()?;
        self.append(
            "assistant/attempt",
            json!({"turn": turn, "step": step, "stream": stream}),
            None,
            false,
        )
        .map(drop)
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
        let tools: Vec<Value> = definitions.iter().map(|tool| tool.to_json()).collect();
        // One attempt per iteration; `agent/request-error` may ask for another.
        loop {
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
            let mut attempt = Attempt::default();
            loop {
                let next = tokio::select! {
                    biased;
                    _ = aborted(&mut shutdown) => None,
                    _ = aborted(&mut caller) => None,
                    next = stream.next() => next,
                };
                self.pump();
                let Some(chunk) = next else { break };
                attempt.push(&chunk).map_err(settlement)?;
            }
            drop(stream);
            if self.cancelled() {
                // A started attempt settles before the cancellation surfaces:
                // its interrupted content, or the bare attempt.
                let content = attempt.interrupted_content();
                if content.is_empty() {
                    self.append_attempt(turn, step, &mut attempt)
                        .map_err(settlement)?;
                } else {
                    let message = json!({
                        "role": "assistant",
                        "content": content,
                        "source": attempt.source(&provider, &model, &[]),
                        "id": super::new_id(),
                    });
                    let mut data = Map::new();
                    data.insert("turn".into(), turn.into());
                    data.insert("step".into(), step.into());
                    data.insert("message".into(), message);
                    data.insert("interrupted".into(), true.into());
                    if let Some(usage) = attempt.usage.clone() {
                        data.insert("usage".into(), usage);
                    }
                    data.insert("stream".into(), attempt.records().map_err(settlement)?);
                    self.append("assistant/message", Value::Object(data), None, true)
                        .map_err(settlement)?;
                }
                return Err(canceled());
            }
            let finish = attempt
                .finish
                .clone()
                .unwrap_or_else(|| json!({"type": "finish", "reason": {"kind": "stop"}}));
            let kind = finish["reason"]["kind"]
                .as_str()
                .unwrap_or("stop")
                .to_owned();
            if kind == "error" || kind == "aborted" {
                self.append_attempt(turn, step, &mut attempt)
                    .map_err(settlement)?;
                let failure = finish["reason"]["failure"].clone();
                let input = Arc::new(RequestError {
                    agent: self.handle(),
                    turn,
                    step,
                    provider: provider.clone(),
                    failure: failure.clone(),
                    signal: self.caller.subscribe(),
                });
                let inner: Next<Option<RequestErrorAction>> =
                    Box::new(|| Box::pin(async { Ok(None) }));
                let action = waterfall(self.listeners::<AgentRequestError>(), input, inner)
                    .await
                    .map_err(settlement)?;
                self.pump();
                if self.cancelled() {
                    return Err(canceled());
                }
                if action == Some(RequestErrorAction::Retry) {
                    continue;
                }
                return Err(AttemptFailure::Provider(ProviderFailure::new(
                    failure["code"].as_str().unwrap_or("UNKNOWN"),
                    failure["message"].as_str().unwrap_or("model call failed"),
                )));
            }
            let content: Vec<Value> = attempt.blocks.values().cloned().collect();
            let calls = content_calls(&content);
            let message = json!({
                "role": "assistant",
                "content": content,
                "source": attempt.source(&provider, &model, &content),
                "id": super::new_id(),
            });
            let mut data = Map::new();
            data.insert("turn".into(), turn.into());
            data.insert("step".into(), step.into());
            data.insert("message".into(), message);
            if let Some(usage) = attempt.usage.clone() {
                data.insert("usage".into(), usage);
            }
            data.insert("stream".into(), attempt.records().map_err(settlement)?);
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
            // Fires on the caller's cancel and on shutdown (dispose sets both).
            let signal = self.caller.subscribe();
            tools
                .execute(&self.handle(), turn, step, &calls, &signal)
                .await
                .map_err(settlement)?;
            return Ok(StepProgress::Continue);
        }
    }

    async fn turn_stopping(self: Arc<Self>, turn: u64) -> Result<(), AttemptFailure> {
        self.pump();
        for listener in self.listeners::<AgentTurnStopping>() {
            let result = listener(self.handle(), turn, self.caller.subscribe()).await;
            self.pump();
            result.map_err(settlement)?;
        }
        Ok(())
    }
}

/// One model attempt as streamed: its records, closed blocks, open text, usage
/// and finish.
#[derive(Default)]
struct Attempt {
    accumulator: crate::session_generation::AssistantStreamAccumulator,
    blocks: BTreeMap<u64, Value>,
    /// Text and reasoning still streaming, by block index.
    partial: BTreeMap<u64, (String, String)>,
    usage: Option<Value>,
    finish: Option<Value>,
}

impl Attempt {
    fn push(&mut self, chunk: &Value) -> Result<(), String> {
        let raw = to_raw_value(chunk).map_err(|error| error.to_string())?;
        self.accumulator.chunk(super::now_ms(), &raw)?;
        let index = chunk["index"].as_u64().unwrap_or(0);
        match chunk["type"].as_str().unwrap_or_default() {
            "block-start" => {
                let kind = chunk["blockType"].as_str().unwrap_or_default().to_owned();
                self.partial.insert(index, (kind, String::new()));
            }
            kind @ ("text-delta" | "reasoning-delta") => {
                let block = if kind == "text-delta" {
                    "text"
                } else {
                    "reasoning"
                };
                self.partial
                    .entry(index)
                    .or_insert_with(|| (block.to_owned(), String::new()))
                    .1
                    .push_str(chunk["text"].as_str().unwrap_or_default());
            }
            "block-end" => {
                self.partial.remove(&index);
                self.blocks.insert(index, chunk["block"].clone());
            }
            "usage" => self.usage = Some(chunk["usage"].clone()),
            "finish" => self.finish = Some(chunk.clone()),
            _ => {}
        }
        Ok(())
    }

    /// The attempt's stream records; read once, when the attempt settles.
    fn records(&mut self) -> Result<Value, String> {
        let accumulator = std::mem::take(&mut self.accumulator);
        serde_json::to_value(accumulator.serialize()?).map_err(|error| error.to_string())
    }

    /// Content an interrupted attempt keeps: closed and open text and
    /// reasoning with visible text; never tool calls.
    fn interrupted_content(&self) -> Vec<Value> {
        let indexes: BTreeSet<u64> = self
            .blocks
            .keys()
            .chain(self.partial.keys())
            .copied()
            .collect();
        let mut content = Vec::new();
        for index in indexes {
            let block = match (self.blocks.get(&index), self.partial.get(&index)) {
                (Some(block), _) => block.clone(),
                (None, Some((kind, text))) if kind == "text" || kind == "reasoning" => {
                    json!({"type": kind, "text": text})
                }
                _ => continue,
            };
            let visible = block["text"]
                .as_str()
                .is_some_and(|text| !text.trim().is_empty());
            if matches!(block["type"].as_str(), Some("text" | "reasoning")) && visible {
                content.push(block);
            }
        }
        content
    }

    fn source(&self, provider: &str, model: &str, content: &[Value]) -> Value {
        let mut source = json!({"kind": "model", "provider": provider, "model": model});
        if let Some(state) = self
            .finish
            .as_ref()
            .and_then(|finish| finish.get("replayState"))
        {
            let retained: Vec<Value> = content
                .iter()
                .map(|block| json!({"type": block["type"]}))
                .collect();
            source["replayState"] = json!({"response": state["response"], "blocks": retained});
        }
        source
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
    /// The `workingDirectory` service's answer, else the header directory.
    fn cwd(&self) -> String {
        match working_directory(&self.ctx) {
            Some(service) => service.get(self),
            None => self.header["cwd"].as_str().unwrap_or_default().to_owned(),
        }
    }
    fn context(&self) -> Context {
        self.scope.clone()
    }
    /// Commit one event; once committed, the sequence number is returned
    /// whatever its observers do.
    fn append(
        &self,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<u64, String> {
        if self.publishing_on_current_thread() {
            return Err(
                "session append cannot reenter while another append is being published".into(),
            );
        }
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
            .get((from as usize).min(end)..end)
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
    fn start_source(&self) -> SessionStartSource {
        *self.source.lock().unwrap()
    }
    fn inherited_event_count(&self) -> u64 {
        self.sync();
        self.observed.lock().unwrap().inherited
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
    pending: VecDeque<Notice>,
    /// A delivery loop is running.
    delivering: bool,
    /// The thread running `session/event` observers, while they run.
    publishing: Option<std::thread::ThreadId>,
    /// The fork-inherited prefix length: the seq of the last inherited
    /// `session/end-seed` marker.
    inherited: u64,
}

impl Observed {
    /// Advance the inbox mirror by one event and queue its notices
    /// (packages/core/agent-loop/src/inbox.ts `mutate` and `claim`).
    fn fold(&mut self, event: &Arc<Value>) {
        self.pending.push_back(Notice::Event(event.clone()));
        match event["type"].as_str() {
            Some("turn/start") => self.open_turn = js_index(&event["data"]["turn"]) as u64,
            Some("agent/inbox/spliced") => {
                let data = &event["data"];
                let queue = if data["target"] == "next-step" {
                    &mut self.next_step
                } else {
                    &mut self.next_turn
                };
                let start = js_index(&data["start"]).min(queue.len());
                let count = js_index(&data["removedCount"]).min(queue.len() - start);
                let inserted: Vec<Value> =
                    data["inserted"].as_array().cloned().unwrap_or_default();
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

/// A non-negative integral JSON number as an index, whether the writer
/// stored it as an integer or as a float such as `1.0` (JS numbers);
/// anything else reads as 0.
fn js_index(value: &Value) -> usize {
    value
        .as_f64()
        .filter(|number| number.is_finite() && *number >= 0.0 && number.fract() == 0.0)
        .map_or(0, |number| number as usize)
}

/// The scope fiber of one agent: no runtime of its own.
struct AgentScope;
impl Plugin for AgentScope {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-agent#scope"
    }
    fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
        Ok(())
    }
}

/// The `agents` service: live agents by id.
pub struct Agents {
    ctx: Context,
    persistence: Arc<SessionPersistence>,
    agents: Mutex<Vec<Arc<Agent>>>,
    /// The installed loop configuration (`dsh-agent-loop`), when installed.
    factory: Mutex<Option<Value>>,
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

    /// The live agents in registration order.
    pub fn list(&self) -> Vec<AgentRef> {
        self.agents
            .lock()
            .unwrap()
            .iter()
            .map(|agent| agent.clone() as AgentRef)
            .collect()
    }

    fn require_loop(&self) -> Result<(), String> {
        if self.factory.lock().unwrap().is_some() {
            Ok(())
        } else {
            Err("no agent loop is installed (the agent-loop row is not active)".into())
        }
    }

    fn adopt(
        &self,
        header: &Header,
        session: Arc<BufferedSessionEvents>,
        provider: &str,
        model: &str,
        source: SessionStartSource,
    ) -> Result<Arc<Agent>, String> {
        let mut header_json = serde_json::to_value(header).unwrap_or(Value::Null);
        if let Value::Object(map) = &mut header_json {
            let mut ordered = Map::new();
            ordered.insert("type".into(), "session".into());
            ordered.extend(std::mem::take(map));
            *map = ordered;
        }
        let id = String::from_utf16_lossy(&header.id.0);
        let fiber = self.ctx.plugin(
            Arc::new(AgentScope),
            Value::Null,
            Scope {
                receiver: Some(id.clone()),
                ..Scope::default()
            },
        )?;
        let scope = self.ctx.for_fiber(fiber);
        let request = session.request_state().unwrap_or_default();
        let agent = Arc::new_cyclic(|me| Agent {
            me: me.clone(),
            ctx: self.ctx.clone(),
            scope,
            id,
            header: header_json,
            source: Mutex::new(source),
            session,
            observed: Mutex::default(),
            selection: Mutex::new((provider.to_owned(), model.to_owned())),
            request: Mutex::new(request),
            projection: Mutex::default(),
            running: Mutex::new(false),
            idle: watch::channel(true).0,
            shutdown: watch::channel(false).0,
            caller: watch::channel(false).0,
            cancel_reason: CancelReason::default(),
        });
        self.agents.lock().unwrap().push(agent.clone());
        Ok(agent)
    }

    /// Announce an agent (`AgentRegistry.announce`): `agent/created` runs
    /// serially for it, with `agent.start_source()` telling why; a failure
    /// removes it and fires `agent/disposed`.
    async fn announce(&self, agent: &Arc<Agent>) -> Result<(), String> {
        for listener in self.ctx.listeners_for::<AgentCreated>(&agent.id) {
            if let Err(error) = listener(agent.handle()).await {
                if let Err(disposal) = self.detach(agent).await {
                    self.ctx.warn(format!("agent {}: {disposal}", agent.id));
                }
                return Err(error);
            }
        }
        Ok(())
    }

    /// Remove an agent, dispose it and fire `agent/disposed`.
    async fn detach(&self, agent: &Arc<Agent>) -> Result<(), String> {
        self.agents
            .lock()
            .unwrap()
            .retain(|live| !Arc::ptr_eq(live, agent));
        let result = agent.dispose(&self.persistence).await;
        let handle = agent.handle();
        for listener in self.ctx.listeners_for::<AgentDisposed>(&agent.id) {
            contained(&self.ctx, AgentDisposed::NAME, || listener(&handle));
        }
        result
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
        self.require_loop()?;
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
        let agent = match self.adopt(
            &header,
            session.clone(),
            provider,
            model,
            SessionStartSource::Startup,
        ) {
            Ok(agent) => agent,
            Err(error) => {
                self.persistence.dispose(&session).await?;
                return Err(error);
            }
        };
        self.announce(&agent).await?;
        agent.sync_silently();
        Ok(agent)
    }

    /// Restore a stored Session (`agents.resume`): an interrupted turn is
    /// repaired under the write handle, then the agent is announced with
    /// source `resume`.
    pub async fn resume(
        &self,
        id: &str,
        provider: &str,
        model: &str,
    ) -> Result<Arc<Agent>, String> {
        self.require_loop()?;
        if self.get(id).is_some() {
            return Err(format!("SDK session is already open or opening: {id}"));
        }
        let header = self
            .persistence
            .store
            .header_for_id(&id.into())?
            .ok_or_else(|| format!("session \"{id}\" was not found"))?;
        let session = self.persistence.open(id)?;
        if let Err(error) = session.recover_interrupted_turn() {
            self.persistence.dispose(&session).await?;
            return Err(error);
        }
        let agent = match self.adopt(
            &header,
            session.clone(),
            provider,
            model,
            SessionStartSource::Resume,
        ) {
            Ok(agent) => agent,
            Err(error) => {
                self.persistence.dispose(&session).await?;
                return Err(error);
            }
        };
        agent.sync_silently();
        self.announce(&agent).await?;
        agent.sync_silently();
        Ok(agent)
    }

    /// Dispose the agent registered under `id` now (`agents.dispose`).
    pub async fn dispose(&self, id: &str) -> Result<(), String> {
        let agent = self.get(id).ok_or_else(|| format!("unknown agent {id}"))?;
        self.detach(&agent).await
    }

    /// Dispose exactly this agent; a handle already disposed (or replaced
    /// by a newer agent with the same id) is left alone.
    pub async fn dispose_agent(&self, agent: &Arc<Agent>) -> Result<(), String> {
        let registered = self
            .agents
            .lock()
            .unwrap()
            .iter()
            .any(|live| Arc::ptr_eq(live, agent));
        if registered {
            self.detach(agent).await
        } else {
            Ok(())
        }
    }

    /// Dispose every agent: abort owned work, wait for each loop, close writers.
    pub async fn dispose_all(&self) -> Result<(), String> {
        let agents: Vec<Arc<Agent>> = self.agents.lock().unwrap().clone();
        let mut errors = Vec::new();
        for agent in agents {
            if let Err(error) = self.detach(&agent).await {
                errors.push(error);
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

/// `@deepseek-ai/dsh-agent`: the `agents` service.
struct AgentPlugin;

impl Plugin for AgentPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-agent"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["sessionPersistence", "llm"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let persistence = ctx
            .get::<SessionPersistence>("sessionPersistence")
            .ok_or("the sessionPersistence service is unavailable")?;
        let agents = Arc::new(Agents {
            ctx: ctx.clone(),
            persistence,
            agents: Mutex::default(),
            factory: Mutex::default(),
        });
        ctx.provide("agents", agents, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

/// `@deepseek-ai/dsh-agent-loop`: installs the loop factory as its owned
/// effect; unloading it disposes the agents it drives.
struct AgentLoopPlugin;

impl Plugin for AgentLoopPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-agent-loop"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let agents = ctx
            .get::<Agents>("agents")
            .ok_or("the agents service is unavailable")?;
        {
            let mut factory = agents.factory.lock().unwrap();
            if factory.is_some() {
                return Err("an agent loop is already installed".into());
            }
            *factory = Some(config);
        }
        let owner = ctx.clone();
        ctx.effect_async(move || {
            Box::pin(async move {
                *agents.factory.lock().unwrap() = None;
                if let Err(error) = agents.dispose_all().await {
                    owner.warn(format!("disposing agents: {error}"));
                }
            })
        })?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        "@deepseek-ai/dsh-agent" => Some(Arc::new(AgentPlugin)),
        "@deepseek-ai/dsh-agent-loop" => Some(Arc::new(AgentLoopPlugin)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn inbox_notices_follow_committed_splices() {
        use crate::session_files::{Encoding, SessionStore, CURRENT};
        let root = tempfile::tempdir().unwrap();
        let sessions = crate::sqlite_sessions::LiveSqliteSessions::new(Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        }));
        let header = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: WireText::from("notices"),
            created_at: 1,
            cwd: Some(root.path().to_string_lossy().as_ref().into()),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let session = sessions.create(&header, None).unwrap().unwrap();
        let message = |text: &str| InboxMessage::schedule_reminder(&WireText::from(text)).unwrap();
        session.append_inbox(InboxTarget::NextTurn, message("a")).unwrap();
        session.append_inbox(InboxTarget::NextTurn, message("b")).unwrap();
        session.append_inbox(InboxTarget::NextStep, message("c")).unwrap();
        let turn = session.open_turn().unwrap();
        assert_eq!(session.claim_inbox(InboxTarget::NextTurn).unwrap().len(), 2);
        session.clear_inbox().unwrap();

        let mut observed = Observed::default();
        for text in session.logical_events().unwrap() {
            let event: Value = serde_json::from_str(&text).unwrap();
            if event["type"] != "session" {
                observed.fold(&Arc::new(event));
            }
        }
        let (mut inserted, mut claimed, mut discarded) = (0, Vec::new(), 0);
        for notice in observed.pending {
            match notice {
                Notice::Inserted(_) => inserted += 1,
                Notice::Claimed(_, turn) => claimed.push(turn),
                Notice::Discarded(_) => discarded += 1,
                Notice::Event(_) => {}
            }
        }
        assert_eq!(inserted, 3);
        assert_eq!(claimed, vec![turn, turn]);
        assert_eq!(discarded, 1);
        assert!(observed.next_turn.is_empty() && observed.next_step.is_empty());
        sessions.dispose(&session).await.unwrap();
        sessions.close().await.unwrap();
    }

    #[test]
    fn js_index_accepts_integral_floats() {
        assert_eq!(js_index(&json!(1.0)), 1);
        assert_eq!(js_index(&json!(3)), 3);
        assert_eq!(js_index(&json!(1.5)), 0);
        assert_eq!(js_index(&json!(-1.0)), 0);
        assert_eq!(js_index(&Value::Null), 0);
    }
}
