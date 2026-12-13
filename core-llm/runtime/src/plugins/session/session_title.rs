//! `@deepseek-ai/dsh-session-title` (packages/session/session-title): the
//! log-backed `sessionTitle` service, its deterministic fallback, and the
//! provider contract an automatic title generator registers through.
//!
//! Design note (original 841f76d → Rust):
//! - The `title` and `titleInput` projections are folds over the Session log
//!   ([`fold_session_title`], [`title_input`]); normalization is the existing
//!   `crate::session_title` port (UTF-16, UTF-8 byte budgets).
//! - The original appends the fallback title from a microtask queued by the
//!   `session/event` listener of a human `user/message`, which runs once the
//!   agent loop awaits the model call: the title follows the step's
//!   `request/header` and `request/context`. This host dispatches
//!   `session/event` while the step's batch is still being published, so the
//!   listener records the fallback as due and it is appended at that same
//!   point: the `llm/stream` hook of the Session's next model call, or the
//!   turn's `agent/turn-stopping` when no call follows.
//! - Provider work follows the original's revisions: a newer human message,
//!   a rename or a refresh supersedes (aborts) older work; a disposed
//!   provider's late result never commits.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentTurnStopping, SessionEvent};
use crate::plugin_host::registries::llm::{GenerateOptions, LlmStream, StreamNext};
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::session_title::{fallback_session_title, normalize_session_title, positive_integer};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-title";

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn text(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// Resolved `Config`: positive integer limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleConfig {
    pub fallback_max_words: f64,
    pub fallback_max_bytes: f64,
    pub max_title_bytes: f64,
}

impl TitleConfig {
    /// The constructor's validation.
    pub fn parse(config: &Value) -> Result<Self, String> {
        if !config.is_object() {
            return Err("session-title: configuration is required".into());
        }
        let field = |name: &str| -> Result<f64, String> {
            let value = config.get(name).and_then(Value::as_f64).unwrap_or(f64::NAN);
            positive_integer(name, value).map_err(|message| format!("session-title: {message}"))
        };
        let parsed = Self {
            fallback_max_words: field("fallbackMaxWords")?,
            fallback_max_bytes: field("fallbackMaxBytes")?,
            max_title_bytes: field("maxTitleBytes")?,
        };
        if parsed.fallback_max_bytes > parsed.max_title_bytes {
            return Err("session-title: fallbackMaxBytes must not exceed maxTitleBytes".into());
        }
        Ok(parsed)
    }
}

/// One eligible human text message (`SessionTitleUserMessage`).
#[derive(Clone, Debug, PartialEq)]
pub struct TitleUserMessage {
    pub seq: u64,
    pub text: String,
}

impl TitleUserMessage {
    pub fn to_json(&self) -> Value {
        json!({"seq": self.seq, "text": self.text})
    }
}

/// `sessionTitleUserMessageOf`: a human `user/message` whose text normalizes
/// to something visible.
pub fn user_message_of(event: &Value) -> Option<TitleUserMessage> {
    if event["type"] != "user/message" || event["data"]["source"]["kind"] != "user" {
        return None;
    }
    let text = event["data"]["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .map(|block| block["text"].as_str().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    let visible = normalize_session_title(&units(&text), MAX_SAFE_INTEGER).ok()?;
    if visible.is_empty() {
        return None;
    }
    Some(TitleUserMessage {
        seq: event["seq"].as_u64()?,
        text,
    })
}

/// The `titleInput` projection: the oldest eligible message, how many were
/// folded, and the newest one's seq.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleInput {
    pub first: Option<TitleUserMessage>,
    pub count: u64,
    pub last_seq: Option<u64>,
}

pub fn title_input(events: &[Value]) -> TitleInput {
    let mut state = TitleInput::default();
    for message in events.iter().filter_map(user_message_of) {
        state.last_seq = Some(message.seq);
        state.count += 1;
        state.first.get_or_insert(message);
    }
    state
}

/// `collectSessionTitleMessages`.
pub fn collect_messages(events: &[Value], through_seq: Option<u64>) -> Vec<TitleUserMessage> {
    let mut messages = Vec::new();
    for event in events {
        if through_seq.is_some_and(|through| event["seq"].as_u64().unwrap_or(0) > through) {
            break;
        }
        messages.extend(user_message_of(event));
    }
    messages
}

/// `copySessionTitleSource`: only the fields of the closed source union.
fn copy_source(source: &Value) -> Value {
    match source["kind"].as_str() {
        Some("provider") => {
            let mut copy = Map::new();
            copy.insert("kind".into(), "provider".into());
            copy.insert("provider".into(), source["provider"].clone());
            if let Some(model) = source.get("model") {
                copy.insert("model".into(), model.clone());
            }
            Value::Object(copy)
        }
        Some(kind) => json!({"kind": kind}),
        None => source.clone(),
    }
}

/// `foldSessionTitle`: the latest `session/title` event as a snapshot
/// (`title`, `messageSeqs`, `source`, `eventSeq`, `updatedAt`).
pub fn fold_session_title(events: &[Value]) -> Option<Value> {
    let event = events
        .iter()
        .rev()
        .find(|event| event["type"] == "session/title")?;
    Some(json!({
        "title": event["data"]["title"],
        "messageSeqs": event["data"]["messageSeqs"],
        "source": copy_source(&event["data"]["source"]),
        "eventSeq": event["seq"],
        "updatedAt": event["time"],
    }))
}

/// When new human prompts start automatic generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutomaticMode {
    FirstPrompt,
    AllPrompts,
}

/// One provider call's immutable input.
pub struct ProviderRequest {
    pub agent: AgentRef,
    pub messages: Vec<TitleUserMessage>,
    /// `{provider, model}` of the current main-request route, when recorded.
    pub route: Option<Value>,
    pub current_title: Option<Value>,
    pub signal: Signal,
}

/// A registered title implementation (`SessionTitleProvider`). `generate`
/// returns the raw result object (`title`, `messageSeqs`, optional `model`),
/// which the service validates.
pub trait SessionTitleProvider: Send + Sync {
    fn id(&self) -> String;
    fn automatic(&self) -> AutomaticMode;
    fn generate(&self, request: ProviderRequest) -> BoxFuture<'static, Result<Value, String>>;
}

/// A rejection of [`SessionTitleService::rename`] or `refresh`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleFailure {
    /// `SessionTitleInvalidError` for a title that normalizes to empty, else `Error`.
    pub name: &'static str,
    pub message: String,
}

impl TitleFailure {
    fn error(message: impl Into<String>) -> Self {
        Self {
            name: "Error",
            message: message.into(),
        }
    }
}

impl std::fmt::Display for TitleFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.message)
    }
}

struct Registration {
    provider: Arc<dyn SessionTitleProvider>,
    closing: AtomicBool,
}

#[derive(Clone)]
struct Pending {
    registration: Arc<Registration>,
    revision: u64,
    through_seq: u64,
}

struct Active {
    id: u64,
    pending: Pending,
    cancel: watch::Sender<bool>,
}

#[derive(Default)]
struct WorkState {
    revision: u64,
    pending: Option<Pending>,
    active: Option<Active>,
    /// A human message requested the fallback; it is appended at the next model call or turn stop.
    fallback_due: bool,
}

/// The `sessionTitle` service.
pub struct SessionTitleService {
    ctx: Context,
    config: TitleConfig,
    registration: Mutex<Option<Arc<Registration>>>,
    work: Mutex<HashMap<String, WorkState>>,
    lifetime: watch::Sender<bool>,
    next_work: Mutex<u64>,
}

impl SessionTitleService {
    fn live(&self, id: &str) -> Option<Arc<Agent>> {
        self.ctx.get::<Agents>("agents")?.get(id)
    }

    fn events(&self, id: &str) -> Vec<Value> {
        self.live(id)
            .map(|agent| super::events_of(&agent))
            .unwrap_or_default()
    }

    fn active(&self) -> bool {
        !*self.lifetime.borrow()
    }

    fn assert_active(&self) -> Result<(), TitleFailure> {
        if self.active() {
            Ok(())
        } else {
            Err(TitleFailure::error("session-title service disposed"))
        }
    }

    fn live_agent(&self, id: &str) -> Result<Arc<Agent>, TitleFailure> {
        self.live(id).ok_or_else(|| {
            TitleFailure::error(format!("session \"{id}\" is not live in this store"))
        })
    }

    /// The latest folded title of one Session, or `None` before any.
    pub fn get(&self, session_id: &str) -> Option<Value> {
        fold_session_title(&self.events(session_id))
    }

    /// Accept an explicit user title: it pins the title, superseding
    /// automatic work and stopping later scheduling.
    pub fn rename(&self, session_id: &str, title: &str) -> Result<Value, TitleFailure> {
        self.assert_active()?;
        let agent = self.live_agent(session_id)?;
        let normalized = normalize_session_title(&units(title), self.config.max_title_bytes)
            .map_err(TitleFailure::error)?;
        if normalized.is_empty() {
            return Err(TitleFailure {
                name: "SessionTitleInvalidError",
                message: "session title must contain visible characters".into(),
            });
        }
        self.supersede(
            session_id,
            "user rename superseded automatic title generation",
        );
        agent
            .append(
                "session/title",
                json!({"title": text(&normalized), "messageSeqs": [], "source": {"kind": "user"}}),
                None,
                false,
            )
            .map_err(TitleFailure::error)?;
        self.get(session_id)
            .ok_or_else(|| TitleFailure::error("renamed title failed to fold"))
    }

    /// Retry the registered provider, or materialize the fallback (re-deriving
    /// it over a user title) when none is registered.
    pub async fn refresh(
        self: &Arc<Self>,
        session_id: &str,
        signal: Option<Signal>,
    ) -> Result<Option<Value>, TitleFailure> {
        let aborted =
            |signal: &Option<Signal>| signal.as_ref().is_some_and(|signal| *signal.borrow());
        if aborted(&signal) {
            return Err(TitleFailure {
                name: "AbortError",
                message: "This operation was aborted".into(),
            });
        }
        self.assert_active()?;
        let agent = self.live_agent(session_id)?;
        let registration = self.registration.lock().unwrap().clone();
        let events = super::events_of(&agent);
        let input = title_input(&events);
        let usable =
            registration.filter(|registration| !registration.closing.load(Ordering::SeqCst));
        let (Some(registration), Some(last_seq)) = (usable, input.last_seq) else {
            let current = fold_session_title(&events);
            let result = match (&current, &input.first) {
                (Some(current), Some(first)) if current["source"]["kind"] == "user" => {
                    self.append_fallback(&agent, first)?;
                    self.get(session_id)
                }
                _ => self.ensure_fallback(&agent)?,
            };
            if aborted(&signal) {
                return Err(TitleFailure {
                    name: "AbortError",
                    message: "This operation was aborted".into(),
                });
            }
            return Ok(result);
        };
        let revision = self.supersede(
            session_id,
            "explicit title refresh superseded older generation",
        );
        let pending = Pending {
            registration,
            revision,
            through_seq: last_seq,
        };
        let (work, cancel) = self.activate(session_id, pending, signal);
        let route = route_of(&events);
        self.run_provider(agent, work, cancel, route).await
    }

    /// Register the sole optional provider until `ctx` disposes it.
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        provider: Arc<dyn SessionTitleProvider>,
    ) -> Result<Effect, String> {
        if provider.id().is_empty() {
            return Err("session-title provider id must be a non-empty string".into());
        }
        let registration = Arc::new(Registration {
            provider,
            closing: AtomicBool::new(false),
        });
        {
            let mut slot = self.registration.lock().unwrap();
            if let Some(current) = slot
                .as_ref()
                .filter(|current| !current.closing.load(Ordering::SeqCst))
            {
                return Err(format!(
                    "session-title provider \"{}\" is already registered",
                    current.provider.id()
                ));
            }
            *slot = Some(registration.clone());
        }
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            registration.closing.store(true, Ordering::SeqCst);
            let Some(this) = this.upgrade() else { return };
            let id = registration.provider.id();
            for state in this.work.lock().unwrap().values_mut() {
                if state
                    .pending
                    .as_ref()
                    .is_some_and(|p| Arc::ptr_eq(&p.registration, &registration))
                {
                    state.pending = None;
                }
                if let Some(active) = state.active.as_ref() {
                    if Arc::ptr_eq(&active.pending.registration, &registration) {
                        let _ = active.cancel.send(true);
                        let _ = id.as_str();
                    }
                }
            }
            let mut slot = this.registration.lock().unwrap();
            if slot
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(current, &registration))
            {
                *slot = None;
            }
        })
    }

    fn supersede(&self, session_id: &str, _reason: &str) -> u64 {
        let mut work = self.work.lock().unwrap();
        let state = work.entry(session_id.to_owned()).or_default();
        if let Some(active) = state.active.as_ref() {
            let _ = active.cancel.send(true);
        }
        state.pending = None;
        state.revision += 1;
        state.revision
    }

    fn activate(
        &self,
        session_id: &str,
        pending: Pending,
        upstream: Option<Signal>,
    ) -> (u64, Signal) {
        let id = {
            let mut next = self.next_work.lock().unwrap();
            *next += 1;
            *next
        };
        let (cancel, receiver) = watch::channel(false);
        if let Some(mut upstream) = upstream {
            let forward = cancel.clone();
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn(async move {
                    crate::plugin_host::registries::aborted(&mut upstream).await;
                    let _ = forward.send(true);
                });
            }
        }
        let mut lifetime = self.lifetime.subscribe();
        let forward = cancel.clone();
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                crate::plugin_host::registries::aborted(&mut lifetime).await;
                let _ = forward.send(true);
            });
        }
        let mut work = self.work.lock().unwrap();
        work.entry(session_id.to_owned()).or_default().active = Some(Active {
            id,
            pending,
            cancel,
        });
        (id, receiver)
    }

    fn assert_current(
        &self,
        session_id: &str,
        work: u64,
        signal: &Signal,
    ) -> Result<(), TitleFailure> {
        self.assert_active()?;
        if *signal.borrow() {
            return Err(TitleFailure {
                name: "AbortError",
                message: "This operation was aborted".into(),
            });
        }
        let current = self
            .work
            .lock()
            .unwrap()
            .get(session_id)
            .and_then(|state| state.active.as_ref().map(|active| active.id))
            == Some(work);
        if !current || self.live(session_id).is_none() {
            return Err(TitleFailure::error(
                "session title generation state changed without cancellation",
            ));
        }
        Ok(())
    }

    async fn run_provider(
        self: &Arc<Self>,
        agent: Arc<Agent>,
        work: u64,
        signal: Signal,
        route: Option<Value>,
    ) -> Result<Option<Value>, TitleFailure> {
        let id = AgentHandle::id(agent.as_ref());
        let result = self
            .provider_attempt(&agent, &id, work, signal, route)
            .await;
        let mut states = self.work.lock().unwrap();
        if let Some(state) = states.get_mut(&id) {
            if state
                .active
                .as_ref()
                .is_some_and(|active| active.id == work)
            {
                state.active = None;
            }
        }
        result
    }

    async fn provider_attempt(
        self: &Arc<Self>,
        agent: &Arc<Agent>,
        id: &str,
        work: u64,
        signal: Signal,
        route: Option<Value>,
    ) -> Result<Option<Value>, TitleFailure> {
        self.assert_current(id, work, &signal)?;
        self.ensure_fallback(agent)?;
        self.assert_current(id, work, &signal)?;
        let (registration, through_seq) = {
            let states = self.work.lock().unwrap();
            let active = states
                .get(id)
                .and_then(|state| state.active.as_ref())
                .ok_or_else(|| {
                    TitleFailure::error(
                        "session title generation state changed without cancellation",
                    )
                })?;
            (
                active.pending.registration.clone(),
                active.pending.through_seq,
            )
        };
        let events = super::events_of(agent);
        let messages = collect_messages(&events, Some(through_seq));
        let current_title = fold_session_title(&events);
        let handle: AgentRef = agent.clone();
        let result = registration
            .provider
            .generate(ProviderRequest {
                agent: handle,
                messages: messages.clone(),
                route,
                current_title,
                signal: signal.clone(),
            })
            .await
            .map_err(TitleFailure::error)?;
        self.assert_current(id, work, &signal)?;
        let (title, seqs, model) =
            validate_result(self.config.max_title_bytes, &result, &messages)?;
        let mut source = Map::new();
        source.insert("kind".into(), "provider".into());
        source.insert("provider".into(), registration.provider.id().into());
        if let Some(model) = model {
            source.insert("model".into(), model);
        }
        agent
            .append(
                "session/title",
                json!({"title": title, "messageSeqs": seqs, "source": Value::Object(source)}),
                None,
                false,
            )
            .map_err(TitleFailure::error)?;
        Ok(self.get(id))
    }
}

/// A validated provider result: title, source seqs, optional model route.
type Accepted = (String, Vec<u64>, Option<Value>);

/// `validateResult`.
fn validate_result(
    max_title_bytes: f64,
    result: &Value,
    messages: &[TitleUserMessage],
) -> Result<Accepted, TitleFailure> {
    {
        if !result.is_object() {
            return Err(TitleFailure::error(
                "session-title provider returned an invalid result",
            ));
        }
        let title = result["title"]
            .as_str()
            .ok_or_else(|| TitleFailure::error("session-title provider title must be a string"))?;
        let title =
            normalize_session_title(&units(title), max_title_bytes).map_err(TitleFailure::error)?;
        if title.is_empty() {
            return Err(TitleFailure::error(
                "session-title provider returned an empty title",
            ));
        }
        let seqs = result["messageSeqs"]
            .as_array()
            .filter(|seqs| !seqs.is_empty())
            .ok_or_else(|| {
                TitleFailure::error(
                    "session-title provider must identify at least one source message seq",
                )
            })?;
        let unordered = || {
            TitleFailure::error(
                "session-title provider messageSeqs must be unique, ordered seqs from the request",
            )
        };
        let mut previous: Option<usize> = None;
        let mut accepted = Vec::new();
        for seq in seqs {
            let number = seq.as_f64().ok_or_else(unordered)?;
            if number.fract() != 0.0 || !(0.0..=MAX_SAFE_INTEGER).contains(&number) {
                return Err(unordered());
            }
            let index = messages
                .iter()
                .position(|message| message.seq as f64 == number)
                .ok_or_else(unordered)?;
            if previous.is_some_and(|previous| index <= previous) {
                return Err(unordered());
            }
            accepted.push(number as u64);
            previous = Some(index);
        }
        let model = match result.get("model") {
            None => None,
            Some(model) => {
                let valid = |key: &str| model[key].as_str().is_some_and(|value| !value.is_empty());
                if !model.is_object() || !valid("provider") || !valid("model") {
                    return Err(TitleFailure::error(
                        "session-title provider result model must contain non-empty provider and model strings",
                    ));
                }
                Some(json!({"provider": model["provider"], "model": model["model"]}))
            }
        };
        Ok((text(&title), accepted, model))
    }
}

impl SessionTitleService {
    fn append_fallback(
        &self,
        agent: &Arc<Agent>,
        first: &TitleUserMessage,
    ) -> Result<(), TitleFailure> {
        let title = fallback_session_title(
            &units(&first.text),
            self.config.fallback_max_words,
            self.config.fallback_max_bytes,
        )
        .map_err(TitleFailure::error)?;
        if title.is_empty() {
            return Ok(());
        }
        agent
            .append(
                "session/title",
                json!({"title": text(&title), "messageSeqs": [first.seq], "source": {"kind": "fallback"}}),
                None,
                false,
            )
            .map(drop)
            .map_err(TitleFailure::error)
    }

    /// `ensureFallback`: the current title, else the appended fallback.
    fn ensure_fallback(&self, agent: &Arc<Agent>) -> Result<Option<Value>, TitleFailure> {
        self.assert_active()?;
        let id = AgentHandle::id(agent.as_ref());
        let events = super::events_of(agent);
        if let Some(current) = fold_session_title(&events) {
            return Ok(Some(current));
        }
        let Some(first) = title_input(&events).first else {
            return Ok(None);
        };
        let title = fallback_session_title(
            &units(&first.text),
            self.config.fallback_max_words,
            self.config.fallback_max_bytes,
        )
        .map_err(TitleFailure::error)?;
        if title.is_empty() {
            return Ok(None);
        }
        if self.live(&id).is_none() {
            return Err(TitleFailure::error(format!(
                "session \"{id}\" is not live in this store"
            )));
        }
        self.append_fallback(agent, &first)?;
        Ok(self.get(&id))
    }

    /// Append a due fallback (the original's deferred `ensureFallback`).
    fn run_due_fallback(&self, session_id: &str) {
        let due = self
            .work
            .lock()
            .unwrap()
            .get_mut(session_id)
            .map(|state| std::mem::take(&mut state.fallback_due))
            .unwrap_or(false);
        if !due || !self.active() {
            return;
        }
        let Some(agent) = self.live(session_id) else {
            return;
        };
        if let Err(error) = self.ensure_fallback(&agent) {
            if self.active() {
                self.ctx.warn(format!(
                    "session \"{session_id}\": fallback title update failed: {error}"
                ));
            }
        }
    }

    fn on_user_message(self: &Arc<Self>, agent: &AgentRef, event: &Value) {
        if user_message_of(event).is_none() || !self.active() {
            return;
        }
        let id = agent.id();
        let events = self.events(&id);
        // A user rename pins the title: no automatic revision may override it.
        let current = fold_session_title(&events);
        if current
            .as_ref()
            .is_some_and(|current| current["source"]["kind"] == "user")
        {
            return;
        }
        let registration = self.registration.lock().unwrap().clone();
        if let Some(registration) = registration.filter(|r| !r.closing.load(Ordering::SeqCst)) {
            let count = title_input(&events).count;
            let header = agent.header();
            let seeded = header["isSeeded"].as_bool().unwrap_or(false)
                || header["seeded"].as_bool().unwrap_or(false);
            let schedule = registration.provider.automatic() == AutomaticMode::AllPrompts
                || (!seeded && header["origin"] != "subagent" && count == 1 && current.is_none());
            if schedule {
                let revision =
                    self.supersede(&id, "newer user message superseded title generation");
                let through_seq = event["seq"].as_u64().unwrap_or(0);
                self.work
                    .lock()
                    .unwrap()
                    .entry(id.clone())
                    .or_default()
                    .pending = Some(Pending {
                    registration,
                    revision,
                    through_seq,
                });
            }
        }
        self.work
            .lock()
            .unwrap()
            .entry(id)
            .or_default()
            .fallback_due = true;
    }

    fn on_request_header(self: &Arc<Self>, agent: &AgentRef, event: &Value) {
        if !self.active() {
            return;
        }
        let id = agent.id();
        let pending = {
            let mut work = self.work.lock().unwrap();
            let Some(state) = work.get_mut(&id) else {
                return;
            };
            match &state.pending {
                Some(pending) if pending.through_seq < event["seq"].as_u64().unwrap_or(0) => {
                    state.pending.take()
                }
                _ => None,
            }
        };
        if let Some(pending) = pending {
            let config = &event["data"]["header"]["config"];
            let route = json!({"provider": config["provider"], "model": config["model"]});
            self.start_pending(&id, pending, route);
        }
    }

    fn on_main_request(self: &Arc<Self>, options: &GenerateOptions) {
        if !self.active() || options.session_id.is_empty() {
            return;
        }
        let pending = {
            let mut work = self.work.lock().unwrap();
            work.get_mut(&options.session_id)
                .and_then(|state| state.pending.take())
        };
        let Some(pending) = pending else { return };
        let events = self.events(&options.session_id);
        let route = route_of(&events);
        let matches = route.as_ref().is_some_and(|route| {
            route["provider"] == options.provider.as_str()
                && route["model"] == options.model.as_str()
        });
        if !matches || !step_started(&events) {
            self.work
                .lock()
                .unwrap()
                .entry(options.session_id.clone())
                .or_default()
                .pending = Some(pending);
            return;
        }
        let route = json!({"provider": options.provider, "model": options.model});
        self.start_pending(&options.session_id, pending, route);
    }

    fn start_pending(self: &Arc<Self>, session_id: &str, pending: Pending, route: Value) {
        let this = self.clone();
        let session_id = session_id.to_owned();
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        runtime.spawn(async move {
            if !this.active() {
                return;
            }
            let current = this.registration.lock().unwrap().clone();
            let revision = this
                .work
                .lock()
                .unwrap()
                .get(&session_id)
                .map(|state| state.revision);
            if !current.is_some_and(|current| Arc::ptr_eq(&current, &pending.registration))
                || pending.registration.closing.load(Ordering::SeqCst)
                || revision != Some(pending.revision)
            {
                return;
            }
            let Some(agent) = this.live(&session_id) else {
                return;
            };
            let (work, signal) = this.activate(&session_id, pending, None);
            if let Err(error) = this
                .run_provider(agent, work, signal.clone(), Some(route))
                .await
            {
                if *signal.borrow() || !this.active() {
                    return;
                }
                this.ctx.warn(format!(
                    "session \"{session_id}\": automatic title generation failed: {error}"
                ));
            }
        });
    }
}

/// `session.requestHeader()?.config` as `{provider, model}`: the latest `request/header`.
fn route_of(events: &[Value]) -> Option<Value> {
    let header = events
        .iter()
        .rev()
        .find(|event| event["type"] == "request/header")?;
    let config = &header["data"]["header"]["config"];
    Some(json!({"provider": config["provider"], "model": config["model"]}))
}

/// `turnBoundaryOf(session).lastStepBoundary.kind === 'start'`: the latest step boundary opened a step.
fn step_started(events: &[Value]) -> bool {
    events
        .iter()
        .rev()
        .find_map(|event| match event["type"].as_str() {
            Some("step/start") => Some(true),
            Some("step/end") => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct SessionTitlePlugin;

impl Plugin for SessionTitlePlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = TitleConfig::parse(&config)?;
        let (lifetime, _) = watch::channel(false);
        let service = Arc::new(SessionTitleService {
            ctx: ctx.clone(),
            config,
            registration: Mutex::default(),
            work: Mutex::default(),
            lifetime,
            next_work: Mutex::new(0),
        });
        ctx.provide("sessionTitle", service.clone(), Some(Arc::new(Opaque)))?;
        let observer = Arc::downgrade(&service);
        ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            let Some(service) = observer.upgrade() else {
                return;
            };
            match event["type"].as_str() {
                Some("user/message") => service.on_user_message(agent, event),
                Some("request/header") => service.on_request_header(agent, event),
                _ => {}
            }
        }))?;
        let requests = Arc::downgrade(&service);
        ctx.on_prepend::<LlmStream>(Arc::new(
            move |options: Arc<GenerateOptions>, next: StreamNext| {
                if let Some(service) = requests.upgrade() {
                    service.run_due_fallback(&options.session_id);
                    service.on_main_request(&options);
                }
                next()
            },
        ))?;
        let stops = Arc::downgrade(&service);
        ctx.on::<AgentTurnStopping>(Arc::new(
            move |agent: AgentRef, _turn: u64, _signal: Signal| {
                if let Some(service) = stops.upgrade() {
                    service.run_due_fallback(&agent.id());
                }
                Box::pin(async { Ok(()) })
            },
        ))?;
        let disposed = service.clone();
        ctx.effect(move || {
            let _ = disposed.lifetime.send(true);
            *disposed.registration.lock().unwrap() = None;
            for state in disposed.work.lock().unwrap().values_mut() {
                state.pending = None;
                if let Some(active) = state.active.as_ref() {
                    let _ = active.cancel.send(true);
                }
            }
            disposed.work.lock().unwrap().clear();
        })?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(SessionTitlePlugin)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"{"fallbackMaxWords":8,"fallbackMaxBytes":80,"maxTitleBytes":80}"#;

    fn prompt(seq: u64, kind: &str, blocks: Value) -> Value {
        json!({"type": "user/message", "seq": seq, "time": seq + 1, "data": {"content": blocks, "source": {"kind": kind}}})
    }

    fn text_prompt(seq: u64, text: &str) -> Value {
        prompt(seq, "user", json!([{"type": "text", "text": text}]))
    }

    /// service-contracts.spec.ts: "requires explicit positive limits ...".
    #[test]
    fn config_requires_positive_limits() {
        let config: Value = serde_json::from_str(CONFIG).unwrap();
        assert!(TitleConfig::parse(&config).is_ok());
        for missing in [Value::Null, json!(1)] {
            assert_eq!(
                TitleConfig::parse(&missing).unwrap_err(),
                "session-title: configuration is required"
            );
        }
        let with = |key: &str, value: Value| {
            let mut config = config.clone();
            config[key] = value;
            TitleConfig::parse(&config).unwrap_err()
        };
        assert!(with("fallbackMaxWords", json!(0))
            .contains("fallbackMaxWords must be a positive integer"));
        assert!(with("fallbackMaxWords", json!(1.5))
            .contains("fallbackMaxWords must be a positive integer"));
        assert_eq!(
            with("fallbackMaxBytes", json!(81)),
            "session-title: fallbackMaxBytes must not exceed maxTitleBytes"
        );
    }

    /// session-title.spec.ts: "waits through synthetic, empty, and non-text messages".
    #[test]
    fn only_visible_human_text_is_title_input() {
        let events = [
            json!({"type": "turn/start", "seq": 0, "time": 1, "data": {"turn": 1}}),
            prompt(1, "seed", json!([{"type": "text", "text": "plugin text"}])),
            prompt(
                2,
                "user",
                json!([{"type": "reasoning", "text": "not visible text"}]),
            ),
            text_prompt(3, " \n\t "),
            text_prompt(4, "first real prompt"),
            text_prompt(5, "later prompt"),
        ];
        let input = title_input(&events);
        assert_eq!(
            input.first,
            Some(TitleUserMessage {
                seq: 4,
                text: "first real prompt".into()
            })
        );
        assert_eq!((input.count, input.last_seq), (2, Some(5)));
        assert_eq!(collect_messages(&events, Some(4)).len(), 1);
        assert!(title_input(&events[..4]).first.is_none());
    }

    /// session-title.spec.ts: "folds the latest title event during replay" and "folds an empty ... log".
    #[test]
    fn folds_the_latest_title() {
        assert_eq!(fold_session_title(&[]), None);
        let events = [
            json!({"type": "session/title", "seq": 0, "time": 5, "data": {"title": "Earlier", "messageSeqs": [1], "source": {"kind": "fallback"}}}),
            json!({"type": "session/title", "seq": 1, "time": 7, "data": {"title": "Later", "messageSeqs": [1, 4], "source": {"kind": "provider", "provider": "test-provider", "model": {"provider": "mock", "model": "title-model"}, "extra": 1}}}),
        ];
        assert_eq!(
            fold_session_title(&events),
            Some(
                json!({"title": "Later", "messageSeqs": [1, 4], "source": {"kind": "provider", "provider": "test-provider", "model": {"provider": "mock", "model": "title-model"}}, "eventSeq": 1, "updatedAt": 7})
            )
        );
    }

    /// session-title.spec.ts: the first fallback from a padded multi-line prompt.
    #[test]
    fn fallback_from_the_first_prompt() {
        let config = TitleConfig::parse(&serde_json::from_str(CONFIG).unwrap()).unwrap();
        let title = fallback_session_title(
            &units("  Build\nlog-backed session titles please  "),
            config.fallback_max_words,
            config.fallback_max_bytes,
        )
        .unwrap();
        assert_eq!(text(&title), "Build log-backed session titles please");
    }

    /// service-contracts.spec.ts: "rejects malformed provider results without replacing the fallback".
    #[test]
    fn rejects_malformed_provider_results() {
        let messages = [
            TitleUserMessage {
                seq: 1,
                text: "First source".into(),
            },
            TitleUserMessage {
                seq: 3,
                text: "Second source".into(),
            },
        ];
        let cases = [
            (json!(null), "invalid result"),
            (json!(1), "invalid result"),
            (
                json!({"title": 1, "messageSeqs": [1]}),
                "title must be a string",
            ),
            (
                json!({"title": "\u{1b}[31m", "messageSeqs": [1]}),
                "empty title",
            ),
            (json!({"title": "valid"}), "at least one source message"),
            (
                json!({"title": "valid", "messageSeqs": []}),
                "at least one source message",
            ),
            (
                json!({"title": "valid", "messageSeqs": ["not-a-seq"]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1.5]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [-1]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [999]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1, 1]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [3, 1]}),
                "unique, ordered seqs",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": null}),
                "provider result model",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": "route"}),
                "provider result model",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": {"provider": 1, "model": "m"}}),
                "provider result model",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": {"provider": "", "model": "m"}}),
                "provider result model",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": {"provider": "p", "model": 1}}),
                "provider result model",
            ),
            (
                json!({"title": "valid", "messageSeqs": [1], "model": {"provider": "p", "model": ""}}),
                "provider result model",
            ),
        ];
        for (value, error) in cases {
            let failure = validate_result(80.0, &value, &messages).unwrap_err();
            assert!(
                failure.message.contains(error),
                "{value}: {}",
                failure.message
            );
        }
        let accepted = validate_result(80.0, &json!({"title": "  Good\ttitle ", "messageSeqs": [1, 3], "model": {"provider": "p", "model": "m", "x": 1}}), &messages).unwrap();
        assert_eq!(
            accepted,
            (
                "Good title".into(),
                vec![1, 3],
                Some(json!({"provider": "p", "model": "m"}))
            )
        );
    }

    #[test]
    fn steps_and_routes_follow_the_log() {
        let events = [
            json!({"type": "step/start", "seq": 0}),
            json!({"type": "request/header", "seq": 1, "data": {"header": {"config": {"provider": "deepseek", "model": "m", "other": 1}}}}),
        ];
        assert!(step_started(&events));
        assert_eq!(
            route_of(&events),
            Some(json!({"provider": "deepseek", "model": "m"}))
        );
        assert!(!step_started(&[
            json!({"type": "step/start"}),
            json!({"type": "step/end"})
        ]));
    }
}
