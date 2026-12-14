//! INTERIM HOST SEAMS for the agentflow packages.
//!
//! Every host service or method the original packages use that the Rust
//! spine does not expose yet is reached through ONE seam here, named after
//! the original service or method. Package code never derives these facts
//! itself, so the spine's real implementation replaces a seam body without
//! touching package code. Each seam states its interim derivation and, where
//! it can differ observably from the original, the report lists it as a
//! known difference.
//!
//! - [`SessionHandle`] — the original `Session` (`snapshotEvents`,
//!   `eventAt`, `seq`, `append(type, data, { surfaceOp, sourceEventSeqs })`,
//!   `sessions.flush`). Interim: the live [`Agent`] of the `agents` service
//!   and its `BufferedSessionEvents`.
//! - [`SessionProjections`] — `ctx.sessionProjections.register(def)` and
//!   `ProjectionHandle.stateOf(session)`. Interim: fold the whole log on
//!   every read (no checkpoints, no wire view). The host's
//!   `registries::projections::SessionProjections` exists, but no host
//!   plugin provides it as the `sessionProjections` service yet.
//! - [`TurnBoundary`] — `ctx.agents.turnBoundaryOf(session)`. Interim: the
//!   original pure fold (packages/core/agent/src/projection.ts) over the log.
//! - [`AgentStatusTracker`] — `agent.status`. No longer interim: reads the
//!   host's `AgentHandle::status()`.
//! - [`Initiator`] — `ctx.agents.currentInitiator()` /
//!   `withoutInitiator()`. Interim: a task-local set only around agentflow's
//!   own tool bodies (the original sets it for the agent's whole driver turn).
//! - [`AgentControl`] — `agent.followup/steer/cancel`, `agent.inbox.remove/
//!   prepend` and inbox membership. Interim: the live `Agent` and its Session
//!   inbox; `cancel` maps the original reason to the host's `CancelCause`.
//! - [`publishing`] — the pinned Session's `entry.appending` refusal of a
//!   nested append (core/session index.ts:659). No longer interim: the
//!   host's `Agent::publishing_on_current_thread()` (spine ask 43).
//! - [`AgentOptions`] — `agent.options` provider/model. Interim: the
//!   selection last seen on the agent's `agent/pre-step`.
//! - [`ToolRunContextExt`] — `exec.deferContext(message)`. Interim: the
//!   message is injected into the agent's next-step inbox (it reaches the
//!   model at the next step instead of right after the `tool/result`).
//! - [`ToolsAdmission`] — `ctx.tools.get(name, agent)`. Interim: the global
//!   registry definitions (no per-agent admission).
//! - [`SessionSurface`] — `session.surface.nodes`,
//!   `surface.replaceGeneration`, `session.requestHeader()`,
//!   `deriveEventMessage(event)` with registered message projections
//!   (`image/offload`). Interim: a pure fold of the log's `surfaceOp`s.
pub use crate::agent_inbox_driver::CancelCause;
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::session_inbox::{InboxMessage, InboxTarget};
use crate::sqlite_sessions::{SessionEventInput, SessionSurfaceOperation};
use serde_json::{value::to_raw_value, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// How an appended event relates to the model-visible surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceOp {
    /// Log-only event.
    None,
    Append,
    Replace { start: u64, end: u64 },
}

/// The original `Session` as the agentflow packages use it.
pub trait SessionHandle: Send + Sync {
    fn id(&self) -> String;
    /// `snapshotEvents()`: every logical event after the header, by seq.
    fn events(&self) -> Result<Vec<Value>, String>;
    /// `session.append(type, data, options)`: returns the committed seq.
    fn append(
        &self,
        kind: &str,
        data: Value,
        sources: Option<Vec<u64>>,
        op: SurfaceOp,
    ) -> Result<u64, String>;
    /// `ctx.sessions.flush(session)`.
    fn flush(&self) -> BoxFuture<'static, Result<(), String>>;
}

/// Resolve the exact live agent behind an [`AgentRef`].
pub fn live_agent(agent: &AgentRef) -> Result<Arc<Agent>, String> {
    let ctx = agent.context();
    let agents = ctx
        .get::<Agents>("agents")
        .ok_or("the agents service is unavailable")?;
    agents
        .get(&agent.id())
        .ok_or_else(|| format!("agent \"{}\" is not live in this registry", agent.id()))
}

/// Whether `agent` is the registry's live instance (`ctx.agents.get(id) === agent`).
pub fn is_live(agent: &AgentRef) -> bool {
    live_agent(agent).is_ok_and(|live| {
        std::ptr::addr_eq(Arc::as_ptr(&live), Arc::as_ptr(agent) as *const Agent)
    })
}

struct LiveSession(Arc<Agent>);

impl SessionHandle for LiveSession {
    fn id(&self) -> String {
        crate::plugin_host::registries::AgentHandle::id(&*self.0)
    }
    fn events(&self) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        for text in self.0.session().logical_events()? {
            let event: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
            if event["type"] == "session" {
                continue;
            }
            out.push(event);
        }
        Ok(out)
    }
    fn append(
        &self,
        kind: &str,
        data: Value,
        sources: Option<Vec<u64>>,
        op: SurfaceOp,
    ) -> Result<u64, String> {
        let input = SessionEventInput {
            event_type: kind.into(),
            data: to_raw_value(&data).map_err(|error| error.to_string())?,
            source_event_seqs: sources,
            surface_op: match op {
                SurfaceOp::None => None,
                SurfaceOp::Append => Some(SessionSurfaceOperation::Append),
                SurfaceOp::Replace { start, end } => Some(SessionSurfaceOperation::Replace {
                    start_seq: start,
                    end_seq: end,
                }),
            },
        };
        if self.0.publishing_on_current_thread() {
            return Err(REENTRANT_APPEND.into());
        }
        let committed = self.0.session().append(vec![input])?;
        let seq = committed
            .first()
            .and_then(|raw| serde_json::from_str::<Value>(raw.get()).ok())
            .and_then(|event| event["seq"].as_u64())
            .ok_or("appended event has no sequence")?;
        self.0.pump();
        Ok(seq)
    }
    fn flush(&self) -> BoxFuture<'static, Result<(), String>> {
        let agent = self.0.clone();
        Box::pin(async move { agent.session().flush(None).await.map(drop) })
    }
}

/// The pinned Session's refusal of a nested append (core/session
/// index.ts:659).
pub const REENTRANT_APPEND: &str = "session append cannot reenter while another append is being published";

/// Whether this thread is publishing `agent`'s `session/event`: a goal
/// mutation or append here would reenter it (session index.ts:659).
pub fn publishing(agent: &AgentRef) -> bool {
    live_agent(agent).is_ok_and(|live| live.publishing_on_current_thread())
}

/// `ctx.on('session/event', listener)` for agentflow listeners.
pub fn on_session_event(
    ctx: &Context,
    listener: impl Fn(&AgentRef, &Value) + Send + Sync + 'static,
) -> Result<(), String> {
    ctx.on::<crate::plugin_host::registries::agents::SessionEvent>(Arc::new(
        move |agent: &AgentRef, event: &Value| listener(agent, event),
    ))
    .map(drop)
}

/// The Session of a live agent.
pub fn session_of(agent: &AgentRef) -> Result<Arc<dyn SessionHandle>, String> {
    Ok(Arc::new(LiveSession(live_agent(agent)?)))
}

/// `ProjectionDefinition`: a pure fold of committed Session events.
pub struct ProjectionDefinition<S> {
    pub key: &'static str,
    pub init: fn() -> S,
    pub apply: fn(S, &Value) -> S,
}

/// `ctx.sessionProjections`.
pub struct SessionProjections;

impl SessionProjections {
    /// `register(definition)`: the handle reads `stateOf(session)`.
    pub fn register<S>(definition: ProjectionDefinition<S>) -> ProjectionHandle<S> {
        ProjectionHandle { definition }
    }
}

pub struct ProjectionHandle<S> {
    definition: ProjectionDefinition<S>,
}

impl<S> ProjectionHandle<S> {
    pub fn key(&self) -> &'static str {
        self.definition.key
    }
    /// `stateOf(session)`.
    pub fn state_of(&self, session: &dyn SessionHandle) -> Result<S, String> {
        Ok(self.fold(&session.events()?))
    }
    /// The fold over an explicit event cut.
    pub fn fold(&self, events: &[Value]) -> S {
        events
            .iter()
            .fold((self.definition.init)(), |state, event| (self.definition.apply)(state, event))
    }
}

/// `TurnBoundaryProjection` (packages/core/agent/src/projection.ts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TurnBoundary {
    pub open_turn_start_seq: Option<u64>,
    pub last_step_start_seq: Option<u64>,
    pub last_turn: u64,
}

impl TurnBoundary {
    /// `ctx.agents.turnBoundaryOf(session)` over an event cut.
    pub fn of_events(events: &[Value]) -> Self {
        let mut state = Self::default();
        for event in events {
            let seq = event["seq"].as_u64();
            match event["type"].as_str().unwrap_or_default() {
                "turn/start" => {
                    state.open_turn_start_seq = seq;
                    state.last_turn = event["data"]["turn"].as_u64().unwrap_or(0);
                }
                "turn/end" => state.open_turn_start_seq = None,
                "step/start" => state.last_step_start_seq = seq,
                _ => {}
            }
        }
        state
    }
}

/// `agent.status` (now the host's `AgentHandle::status`).
pub struct AgentStatusTracker;

impl AgentStatusTracker {
    /// Kept for call-site stability; the host tracks status itself.
    pub fn track(_ctx: &Context) -> Result<(), String> {
        Ok(())
    }
    /// `running` or `idle`.
    pub fn status(agent: &AgentRef) -> String {
        agent.status().as_str().to_owned()
    }
}

tokio::task_local! {
    static INITIATOR: Option<String>;
}

/// `ctx.agents.currentInitiator()` / `withoutInitiator()`.
pub struct Initiator;

impl Initiator {
    /// The agent id whose work is running in this task, if any.
    pub fn current() -> Option<String> {
        INITIATOR.try_with(Clone::clone).ok().flatten()
    }
    /// Run `future` as work initiated by `agent`.
    pub async fn with<F: std::future::Future>(agent: &AgentRef, future: F) -> F::Output {
        INITIATOR.scope(Some(agent.id()), future).await
    }
    /// Run `future` outside any initiator (`withoutInitiator`).
    pub async fn without<F: std::future::Future>(future: F) -> F::Output {
        INITIATOR.scope(None, future).await
    }
}

fn inbox_message(value: &Value) -> Result<InboxMessage, String> {
    InboxMessage::from_json(to_raw_value(value).map_err(|error| error.to_string())?)
}

/// The host's same-thread publication guard for the inbox writes the host
/// API does not expose yet (remove, prepend): an append while this thread
/// publishes the session's events is refused (session index.ts:659).
fn refuse_reentry(live: &Agent) -> Result<(), String> {
    if live.publishing_on_current_thread() {
        Err(REENTRANT_APPEND.into())
    } else {
        Ok(())
    }
}

/// The agent methods the packages call.
pub struct AgentControl;

impl AgentControl {
    /// `agent.followup(message)`.
    pub fn followup(agent: &AgentRef, message: &Value) -> Result<(), String> {
        live_agent(agent)?.followup(message.clone())
    }
    /// `agent.steer(message)`: the host's steer, with its re-entry guard and
    /// its post-abort rule (agent.ts:168).
    pub fn steer(agent: &AgentRef, message: &Value) -> Result<(), String> {
        live_agent(agent)?.steer(message.clone())
    }
    /// `agent.inject(message)`.
    pub fn inject(agent: &AgentRef, message: &Value) -> Result<(), String> {
        agent.inject(message.clone())
    }
    /// `agent.cancel(reason, { keepInbox })`.
    pub fn cancel(agent: &AgentRef, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        live_agent(agent)?.cancel(cause, keep_inbox)
    }
    /// `agent.whenIdle()`.
    pub fn when_idle(agent: &AgentRef) -> Result<BoxFuture<'static, ()>, String> {
        let live = live_agent(agent)?;
        Ok(Box::pin(async move { live.when_idle().await }))
    }
    /// `agent.inbox.remove(id)`.
    pub fn inbox_remove(agent: &AgentRef, id: &str) -> Result<bool, String> {
        let live = live_agent(agent)?;
        refuse_reentry(&live)?;
        live.session().replace_inbox(&id.into(), None)
    }
    /// Whether `id` is queued in `nextStep` or `nextTurn`.
    pub fn inbox_contains(agent: &AgentRef, id: &str) -> Result<bool, String> {
        let live = live_agent(agent)?;
        let inbox = live.session().inbox()?;
        let id = crate::wire::WireText::from(id);
        Ok([InboxTarget::NextStep, InboxTarget::NextTurn]
            .into_iter()
            .any(|target| inbox.queue(target).iter().any(|message| *message.id() == id)))
    }
    /// Whether `id` is queued in `agent.inbox.nextTurn`.
    pub fn next_turn_contains(agent: &AgentRef, id: &str) -> Result<bool, String> {
        let live = live_agent(agent)?;
        let inbox = live.session().inbox()?;
        let id = crate::wire::WireText::from(id);
        Ok(inbox
            .queue(InboxTarget::NextTurn)
            .iter()
            .any(|message| *message.id() == id))
    }
    /// `agent.inbox.prepend('next-step', message)`.
    pub fn inbox_prepend_next_step(agent: &AgentRef, message: &Value) -> Result<(), String> {
        let live = live_agent(agent)?;
        refuse_reentry(&live)?;
        live.session()
            .splice_inbox(InboxTarget::NextStep, 0.0, 0.0, vec![inbox_message(message)?])?;
        live.pump();
        Ok(())
    }
}

/// `agent.options` (`{ provider, model }`). Interim: the Rust `AgentHandle`
/// exposes no options, so the selection the agent last proposed a step with
/// (`agent/pre-step` input) stands in; before an agent's first step it is
/// unknown.
#[derive(Default)]
pub struct AgentOptions {
    routes: Mutex<HashMap<String, (String, String)>>,
}

impl AgentOptions {
    /// Record the selection seen on a step proposal.
    pub fn observe(&self, agent: &AgentRef, provider: &str, model: &str) {
        self.routes
            .lock()
            .unwrap()
            .insert(agent.id(), (provider.to_owned(), model.to_owned()));
    }
    /// `completeRoute(agent.options)`.
    pub fn route(&self, agent_id: &str) -> Option<(String, String)> {
        self.routes
            .lock()
            .unwrap()
            .get(agent_id)
            .filter(|(provider, model)| !provider.is_empty() && !model.is_empty())
            .cloned()
    }
    /// Forget a disposed agent.
    pub fn forget(&self, agent: &AgentRef) {
        self.routes.lock().unwrap().remove(&agent.id());
    }
}

/// `exec.deferContext(message)`.
pub struct ToolRunContextExt;

impl ToolRunContextExt {
    pub fn defer_context(agent: &AgentRef, message: &Value) -> Result<(), String> {
        agent.inject(message.clone())
    }
}

/// `ctx.tools.get(name, agent)`.
pub struct ToolsAdmission;

impl ToolsAdmission {
    pub fn admitted(ctx: &Context, name: &str, _agent: &AgentRef) -> bool {
        ctx.get::<Tools>("tools")
            .is_some_and(|tools| tools.definitions().iter().any(|tool| tool.name == name))
    }
}

/// `session.surface` and the per-node derived messages.
#[derive(Clone, Debug, Default)]
pub struct SessionSurface {
    /// Current surface seqs, head to tail.
    pub nodes: Vec<u64>,
    /// Number of committed `replace` operations.
    pub replace_generation: u64,
    /// Message projections applied by `image/offload`, by seq.
    pub projected: HashMap<u64, Value>,
}

/// `deriveEventMessage(event)` without message projections
/// (core/session/src/surface.ts:136): system, developer and assistant
/// messages with empty content derive no message.
pub fn derive_event_message(event: &Value) -> Option<Value> {
    match event["type"].as_str().unwrap_or_default() {
        "user/message" => Some(event["data"].clone()),
        "system/message" | "developer/message" | "assistant/message" => {
            let message = event["data"].get("message")?;
            let empty = message["content"].as_array().is_none_or(Vec::is_empty)
                && message["content"].as_str().is_none_or(str::is_empty);
            (!empty).then(|| message.clone())
        }
        "tool/result" => event["data"].get("message").cloned(),
        _ => None,
    }
}

/// Mark the selected image occurrences offloaded (`offloadMessageImages`).
pub fn offload_message_images(message: &Value, indexes: &[u64]) -> Result<Value, String> {
    let mut message = message.clone();
    let mut image_index = 0u64;
    let mut selected = 0usize;
    if let Some(blocks) = message.get_mut("content").and_then(Value::as_array_mut) {
        for block in blocks {
            if block["type"] == "image" {
                if Some(&image_index) == indexes.get(selected) {
                    if block["offloaded"] == true {
                        return Err(format!(
                            "image/offload: image index {image_index} is already offloaded"
                        ));
                    }
                    block["offloaded"] = Value::Bool(true);
                    selected += 1;
                }
                image_index += 1;
            }
        }
    }
    if selected != indexes.len() {
        return Err(format!(
            "image/offload: image index {} does not exist",
            indexes[selected]
        ));
    }
    Ok(message)
}

impl SessionSurface {
    /// Fold the surface from a contiguous event log.
    pub fn of_events(events: &[Value]) -> Result<Self, String> {
        let mut surface = Self::default();
        for event in events {
            surface.apply(event)?;
        }
        Ok(surface)
    }

    fn apply(&mut self, event: &Value) -> Result<(), String> {
        let seq = event["seq"].as_u64().ok_or("session event has no seq")?;
        if event["type"] == "image/offload" {
            for target in event["data"]["targets"].as_array().into_iter().flatten() {
                let target_seq = target["seq"].as_u64().ok_or("image/offload target seq")?;
                let indexes: Vec<u64> = target["imageIndexes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_u64)
                    .collect();
                let base = match self.projected.get(&target_seq) {
                    Some(message) => message.clone(),
                    None => {
                        return Err(format!(
                            "image/offload: target seq {target_seq} has no projected message"
                        ))
                    }
                };
                self.projected
                    .insert(target_seq, offload_message_images(&base, &indexes)?);
            }
            return Ok(());
        }
        match event.get("surfaceOp") {
            None => {}
            Some(Value::String(op)) if op == "append" => self.nodes.push(seq),
            Some(op) if op["op"] == "replace" => {
                let start = op["startSeq"].as_u64();
                let end = op["endSeq"].as_u64();
                let start_idx = self.nodes.iter().position(|node| Some(*node) == start);
                let end_idx = self.nodes.iter().position(|node| Some(*node) == end);
                match (start_idx, end_idx) {
                    (Some(start_idx), Some(end_idx)) if start_idx <= end_idx => {
                        for removed in self.nodes.splice(start_idx..=end_idx, [seq]).collect::<Vec<_>>() {
                            self.projected.remove(&removed);
                        }
                        self.replace_generation += 1;
                    }
                    _ => return Err(format!("surface replace at seq {seq} has an invalid range")),
                }
            }
            Some(_) => return Err(format!("surface operation at seq {seq} is invalid")),
        }
        if event.get("surfaceOp").is_some() {
            if let Some(message) = derive_event_message(event) {
                self.projected.insert(seq, message);
            }
        }
        Ok(())
    }

    /// The model-visible message of one current node.
    pub fn message(&self, seq: u64) -> Option<&Value> {
        self.projected.get(&seq)
    }
}

/// `session.requestHeader()`: the newest `request/header` envelope.
pub fn request_header(events: &[Value]) -> Option<Value> {
    events
        .iter()
        .rev()
        .find(|event| event["type"] == "request/header")
        .map(|event| event["data"]["header"].clone())
}

/// One settled model-direct tool execution (`ToolExecution` plus its
/// result's `isError`).
pub struct ToolExecution {
    pub agent: AgentRef,
    /// `exec.parent`: the enclosing execution of a nested call. Interim:
    /// always `None`, because only model-direct calls write `tool/call`
    /// Session events.
    pub parent: Option<String>,
    pub name: String,
    pub arguments: Value,
    pub is_error: bool,
}

/// Observer of [`ToolPostExecute`]: returns an additional context message.
pub type PostExecuteObserver = dyn Fn(&ToolExecution) -> Option<Value> + Send + Sync;

/// `tools/post-execute` with `additionalContexts`. Interim: the execution is
/// observed from the `tool/call` / `tool/result` Session events and the
/// returned context is injected into the agent's next-step inbox, so it
/// reaches the model at the next step after the tool results (the original
/// appends it with the result batch).
pub struct ToolPostExecute;

impl ToolPostExecute {
    pub fn on(ctx: &Context, observer: Arc<PostExecuteObserver>) -> Result<(), String> {
        let calls: Arc<Mutex<HashMap<(String, String), (String, Value)>>> = Arc::default();
        let warn = ctx.clone();
        on_session_event(
            ctx,
            move |agent: &AgentRef, event: &Value| {
                let data = &event["data"];
                match event["type"].as_str().unwrap_or_default() {
                    "tool/call" => {
                        calls.lock().unwrap().insert(
                            (agent.id(), data["callId"].as_str().unwrap_or_default().to_owned()),
                            (
                                data["name"].as_str().unwrap_or_default().to_owned(),
                                super::parse_arguments(&data["arguments"]),
                            ),
                        );
                    }
                    "tool/result" => {
                        let call_id = data["message"]["toolCallId"]
                            .as_str()
                            .unwrap_or_default()
                            .to_owned();
                        let Some((name, arguments)) =
                            calls.lock().unwrap().remove(&(agent.id(), call_id))
                        else {
                            return;
                        };
                        let execution = ToolExecution {
                            agent: agent.clone(),
                            parent: None,
                            name,
                            arguments,
                            is_error: data["message"]["isError"] == true,
                        };
                        if let Some(message) = observer(&execution) {
                            if let Err(error) = agent.inject(message) {
                                warn.warn(format!("tools/post-execute context: {error}"));
                            }
                        }
                    }
                    _ => {}
                }
            },
        )?;
        Ok(())
    }
}

/// `ctx.get('userQuestions')` as the plan review uses it: `ask({ questions,
/// agent, signal })`. Interim: the Rust `userQuestions` service
/// (permissions/user_questions) is not in the shared tree yet, so a host
/// adapter provides this channel under `"userQuestions"`; without one the
/// review is unavailable, as when the original runs without the service.
pub trait QuestionChannel: Send + Sync {
    /// The answer (`{ answers: [{ id, selected, custom? }] }`), or the
    /// failure (`code` `ASK_CANCELLED` for a dismissed question).
    fn ask(
        &self,
        agent: &AgentRef,
        questions: Value,
        signal: crate::plugin_host::registries::Signal,
    ) -> BoxFuture<'static, Result<Value, QuestionFailure>>;
}

/// A failed `ask` (`UserQuestionError` or another thrown error).
#[derive(Clone, Debug)]
pub struct QuestionFailure {
    pub message: String,
    pub code: Option<String>,
}

/// The channel as a provided service.
pub struct UserQuestions(pub Arc<dyn QuestionChannel>);

/// The composed review channel, if any.
pub fn user_questions(ctx: &Context) -> Option<Arc<dyn QuestionChannel>> {
    ctx.get::<UserQuestions>("userQuestions").map(|service| service.0.clone())
}
