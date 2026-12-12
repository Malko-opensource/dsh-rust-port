//! `@deepseek-ai/dsh-user-questions` (packages/interaction/user-questions,
//! original 841f76d): the `userQuestions` service. It validates a question
//! batch, asks the agent-scoped `user-questions/request` answerer waterfall,
//! runs the timed foreground wait, and steers a late reply into a continued
//! question.
//!
//! Registration: the plugin provides `userQuestions` as
//! `Arc<UserQuestionService>`; answerers register with
//! `ctx.on::<UserQuestionRequestEvent>(listener)` (scope the registering
//! fiber with `Scope { receiver: Some(agent_id) }` to hear only that agent).
//! The `userQuestions` projection registers while `sessionProjections` is
//! present.
//!
//! Differences from the original host:
//! - The JavaScript error objects become [`QuestionError`]: `kind` records
//!   whether a rejection was a coded harness error, a plain `Error`, or a
//!   non-Error value, which is all the original's classification reads.
//! - `attachWait` returns a channel that yields the one remaining-duration
//!   frame and closes when the claim ends (the async iterable's shape).
//! - The inbox `answer` checks is the live agent's committed inbox: the
//!   pending `next-turn`/`next-step` queues replayed from
//!   `agent/inbox/spliced`, the same events the agent's own inbox mirrors.
//! - `steer` is the live agent's `inject` followed by `wake`.
//! - The Remote gateway (Typert) is not ported; `answer` and `attachWait`
//!   are Rust methods.
pub mod projection;
#[cfg(test)]
mod tests;
pub mod timed_wait;
pub mod types;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentInboxClaimed, AgentInboxDiscarded, SessionEvent};
use crate::plugin_host::registries::projections::{ProjectionHandle, SessionProjections};
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use projection::UserQuestionProjection;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};
pub use timed_wait::{TimedQuestionWait, WaitClaim};
pub use types::*;

pub const PACKAGE: &str = "@deepseek-ai/dsh-user-questions";

/// The default message of a non-Error answerer failure.
const DEFAULT_PROVIDER_FAILURE: &str = "the user-questions answerer failed before the user answered";

/// What a rejection was, as far as the original's classification reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    /// A `HarnessError` (it carries a code by construction).
    Harness,
    /// A plain `Error`.
    Error,
    /// Any other thrown value.
    Value,
}

/// A failure of `ask`, `askTimed` or `answer`, or an answerer's rejection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionError {
    pub name: String,
    pub code: Option<String>,
    /// `None` for a thrown value without a string `message`.
    pub message: Option<String>,
    pub kind: FailureKind,
    pub cause: Option<Box<QuestionError>>,
}

impl std::fmt::Display for QuestionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.message {
            Some(message) => write!(f, "{}: {message}", self.name),
            None => f.write_str(&self.name),
        }
    }
}

impl QuestionError {
    /// `new UserQuestionError(message, code)`.
    pub fn user(message: impl Into<String>, code: &str) -> Self {
        Self {
            name: "UserQuestionError".into(),
            code: Some(code.into()),
            message: Some(message.into()),
            kind: FailureKind::Harness,
            cause: None,
        }
    }

    /// A coded `HarnessError` (or subclass) named `name`.
    pub fn harness(name: &str, message: impl Into<String>, code: &str) -> Self {
        Self { name: name.into(), ..Self::user(message, code) }
    }

    /// A plain `Error` (optionally carrying a `name` and a `code` property).
    pub fn error(name: &str, message: impl Into<String>, code: Option<&str>) -> Self {
        Self {
            name: name.into(),
            code: code.map(str::to_owned),
            message: Some(message.into()),
            kind: FailureKind::Error,
            cause: None,
        }
    }

    /// A thrown non-Error value with this `name`, `code` and `message`.
    pub fn value(name: &str, code: Option<&str>, message: Option<&str>) -> Self {
        Self {
            name: name.into(),
            code: code.map(str::to_owned),
            message: message.map(str::to_owned),
            kind: FailureKind::Value,
            cause: None,
        }
    }

    pub fn with_cause(mut self, cause: QuestionError) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    /// `abortedQuestion(cause?)`.
    pub fn aborted(cause: Option<QuestionError>) -> Self {
        let error = Self::user("ask_user_question was aborted before the user answered", "ASK_ABORTED");
        match cause {
            Some(cause) => error.with_cause(cause),
            None => error,
        }
    }

    /// Whether this is a `UserQuestionError` instance with `code`.
    pub fn is_user(&self, code: &str) -> bool {
        self.is_user_error() && self.code.as_deref() == Some(code)
    }

    fn is_user_error(&self) -> bool {
        self.kind == FailureKind::Harness && self.name == "UserQuestionError"
    }

    /// `restoreUserQuestionError`: a transported record named
    /// `UserQuestionError` with a string message and code becomes one.
    fn restore(self) -> Self {
        if self.is_user_error() {
            return self;
        }
        match (&self.message, &self.code) {
            (Some(message), Some(code)) if self.name == "UserQuestionError" => {
                Self::user(message.clone(), code).with_cause(self)
            }
            _ => self,
        }
    }
}

/// A request for a human answer (`AskUserQuestionRequest`).
#[derive(Clone, Default)]
pub struct AskUserQuestionRequest {
    pub questions: Vec<AskUserQuestionItem>,
    /// The calling agent; must be the exact live root agent.
    pub agent: Option<AgentRef>,
    pub signal: Option<Signal>,
    pub wait: Option<QuestionWait>,
}

/// The tool call a Client card is keyed by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionWait {
    pub call_id: String,
    /// True for a foreground wait that requires a Client claim.
    pub timed: Option<bool>,
}

/// `askTimed`'s result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimedUserQuestionResult {
    Answered(AskUserQuestionAnswer),
    /// `{ pending: true, callId }`.
    Pending { call_id: String },
}

pub type QuestionNext =
    Box<dyn FnOnce() -> BoxFuture<'static, Result<AskUserQuestionAnswer, QuestionError>> + Send>;

/// `user-questions/request` (waterfall): return an answer to claim the
/// request, or call `next()` to delegate. Dispatched to global listeners
/// and to those scoped to the request's agent.
pub struct UserQuestionRequestEvent;
impl Event for UserQuestionRequestEvent {
    const NAME: &'static str = "user-questions/request";
    type Listener = dyn Fn(Arc<AskUserQuestionRequest>, QuestionNext) -> BoxFuture<'static, Result<AskUserQuestionAnswer, QuestionError>>
        + Send
        + Sync;
}

fn chain(
    listeners: Vec<Arc<<UserQuestionRequestEvent as Event>::Listener>>,
    request: Arc<AskUserQuestionRequest>,
) -> BoxFuture<'static, Result<AskUserQuestionAnswer, QuestionError>> {
    let mut next: QuestionNext = Box::new(|| {
        Box::pin(async { Err(QuestionError::user("no user-questions answerer accepted the request", "NO_PROVIDER")) })
    });
    for listener in listeners.into_iter().rev() {
        let request = request.clone();
        let rest = next;
        next = Box::new(move || listener(request, rest));
    }
    next()
}

fn aborted(signal: &Option<Signal>) -> bool {
    signal.as_ref().is_some_and(|signal| *signal.borrow())
}

fn panic_text(panic: Box<dyn std::any::Any + Send>) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "the user-questions answerer panicked".into())
}

/// A reply steered but not yet admitted (`QueuedReply`).
#[derive(Clone, Debug)]
struct QueuedReply {
    message_id: String,
    claimed_turn: Option<u64>,
}

/// Whether `owner` is the live instance `agent` (a Weak keeps its
/// allocation, so the address cannot be reused while it is compared).
fn same_instance(owner: &Weak<dyn AgentHandle>, agent: &AgentRef) -> bool {
    owner.strong_count() > 0 && std::ptr::addr_eq(owner.as_ptr(), Arc::as_ptr(agent))
}

/// One registered foreground wait.
struct WaitEntry {
    agent: Weak<dyn AgentHandle>,
    call_id: String,
    wait: Arc<TimedQuestionWait>,
}

impl WaitEntry {
    fn belongs_to(&self, agent: &AgentRef, call_id: &str) -> bool {
        self.call_id == call_id && same_instance(&self.agent, agent)
    }
}

/// The live foreground waits, and whether unload already drained them: a
/// registration after the drain is refused, never left unclosed.
#[derive(Default)]
struct Waits {
    entries: Vec<WaitEntry>,
    closed: bool,
}

/// Unregisters a wait however `ask_timed` ends, cancellation included.
struct WaitRegistration {
    waits: Arc<Mutex<Waits>>,
    wait: Arc<TimedQuestionWait>,
}

impl Drop for WaitRegistration {
    fn drop(&mut self) {
        self.wait.close(QuestionError::aborted(None));
        self.waits.lock().unwrap().entries.retain(|entry| !Arc::ptr_eq(&entry.wait, &self.wait));
    }
}

/// Steered replies per live agent instance, then call id (the original's
/// `WeakMap<Session, Map<ToolCallId, QueuedReply>>`): a replacement agent
/// with the same id never sees its predecessor's reservations, and the
/// entries of dropped agents are pruned.
#[derive(Default)]
struct QueuedReplies(Vec<(Weak<dyn AgentHandle>, HashMap<String, QueuedReply>)>);

impl QueuedReplies {
    fn prune(&mut self) {
        self.0.retain(|(owner, calls)| owner.strong_count() > 0 && !calls.is_empty());
    }

    fn calls(&mut self, agent: &AgentRef) -> Option<&mut HashMap<String, QueuedReply>> {
        self.prune();
        self.0.iter_mut().find(|(owner, _)| same_instance(owner, agent)).map(|(_, calls)| calls)
    }

    fn entry(&mut self, agent: &AgentRef) -> &mut HashMap<String, QueuedReply> {
        self.prune();
        let index = match self.0.iter().position(|(owner, _)| same_instance(owner, agent)) {
            Some(index) => index,
            None => {
                self.0.push((Arc::downgrade(agent), HashMap::new()));
                self.0.len() - 1
            }
        };
        &mut self.0[index].1
    }
}

fn wait_in(waits: &Waits, agent: &AgentRef, call_id: &str) -> Option<Arc<TimedQuestionWait>> {
    waits.entries.iter().find(|entry| entry.belongs_to(agent, call_id)).map(|entry| entry.wait.clone())
}

/// Replaces `agent.steer(message)` (a test hook, as the original specs stub it).
pub type SteerHook = Arc<dyn Fn(&AgentRef, Value) -> Result<(), String> + Send + Sync>;

/// The `userQuestions` service (`UserQuestionService`).
pub struct UserQuestionService {
    ctx: Context,
    /// Test hook over [`steer`].
    pub steer_hook: Mutex<Option<SteerHook>>,
    /// Test seam: runs as an answer reaches its reservation decision.
    #[cfg(test)]
    pub(crate) reserve_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    projection: Mutex<Option<ProjectionHandle<UserQuestionProjection>>>,
    /// Live foreground waits, keyed by the live agent instance (not its id:
    /// a replacement agent never sees its predecessor's wait) and call id.
    waits: Arc<Mutex<Waits>>,
    /// Steered replies by live agent instance, then call id.
    queued: Mutex<QueuedReplies>,
}

impl UserQuestionService {
    fn new(ctx: &Context) -> Self {
        Self {
            ctx: ctx.clone(),
            steer_hook: Mutex::new(None),
            #[cfg(test)]
            reserve_hook: Mutex::new(None),
            projection: Mutex::new(None),
            waits: Arc::default(),
            queued: Mutex::default(),
        }
    }

    fn is_reserved(&self, agent: &AgentRef, call_id: &str) -> bool {
        self.queued.lock().unwrap().calls(agent).is_some_and(|calls| calls.contains_key(call_id))
    }

    fn release_reply(&self, agent: &AgentRef, call_id: &str, message_id: &str) {
        let mut queued = self.queued.lock().unwrap();
        let Some(calls) = queued.calls(agent) else { return };
        if calls.get(call_id).map(|reply| reply.message_id.as_str()) != Some(message_id) {
            return;
        }
        calls.remove(call_id);
    }

    fn on_claimed(&self, agent: &AgentRef, message: &Value, turn: u64) {
        let source = &message["source"];
        if source["kind"] != "user-question-reply" {
            return;
        }
        let (Some(call_id), Some(id)) = (source["callId"].as_str(), message["id"].as_str()) else { return };
        let mut queued = self.queued.lock().unwrap();
        let calls = queued.entry(agent);
        match calls.get_mut(call_id) {
            None => {
                calls.insert(call_id.to_owned(), QueuedReply { message_id: id.to_owned(), claimed_turn: Some(turn) });
            }
            Some(reply) if reply.message_id == id => reply.claimed_turn = Some(turn),
            Some(_) => {}
        }
    }

    fn on_discarded(&self, agent: &AgentRef, message: &Value) {
        let source = &message["source"];
        if source["kind"] != "user-question-reply" {
            return;
        }
        if let (Some(call_id), Some(id)) = (source["callId"].as_str(), message["id"].as_str()) {
            self.release_reply(agent, call_id, id);
        }
    }

    fn on_session_event(&self, agent: &AgentRef, event: &Value) {
        let data = &event["data"];
        match event["type"].as_str() {
            Some("user/message") if data["source"]["kind"] == "user-question-reply" => {
                if let (Some(call_id), Some(id)) = (data["source"]["callId"].as_str(), data["id"].as_str()) {
                    self.release_reply(agent, call_id, id);
                }
            }
            Some("turn/end") => {
                let turn = projection::js_count(&data["turn"]);
                let mut queued = self.queued.lock().unwrap();
                if let Some(calls) = queued.calls(agent) {
                    calls.retain(|_, reply| reply.claimed_turn.is_none() || reply.claimed_turn != turn);
                }
            }
            _ => {}
        }
    }

    /// The registry's exact live instance of `agent`, refusing a delegated
    /// caller (`assertLiveRoot`).
    fn assert_live_root(&self, agent: &AgentRef) -> Result<Arc<Agent>, QuestionError> {
        let live = self
            .ctx
            .get::<Agents>("agents")
            .and_then(|agents| agents.get(&agent.id()))
            .filter(|live| std::ptr::addr_eq(Arc::as_ptr(live), Arc::as_ptr(agent)))
            .ok_or_else(|| {
                QuestionError::user(
                    "human interaction requires the exact live calling agent when an agent is supplied",
                    "CALLER_NOT_LIVE",
                )
            })?;
        if agent.header()["origin"] == "subagent" {
            return Err(QuestionError::user(
                "human interaction is unavailable while the calling agent is owned by another live agent; include the unresolved question or decision in the child agent's final result",
                "DELEGATED_CALLER",
            ));
        }
        Ok(live)
    }

    fn continued(&self, agent: &dyn AgentHandle) -> Vec<PendingUserQuestion> {
        let Some(handle) = self.projection.lock().unwrap().clone() else {
            return Vec::new();
        };
        handle
            .state_of(agent)
            .fold
            .questions
            .active
            .iter()
            .filter(|question| question.state == UserQuestionState::Continued)
            .cloned()
            .collect()
    }

    /// The `userQuestions` projection state of `agent`, when registered.
    pub fn projection_of(&self, agent: &dyn AgentHandle) -> Option<projection::UserQuestionProjectionState> {
        let handle = self.projection.lock().unwrap().clone()?;
        Some(handle.state_of(agent))
    }

    /// Answer a continued question (`answer`): the reply is steered into the
    /// agent as a user message whose source names the call. `Ok(false)`
    /// when this Session lists no such continued call.
    pub fn answer(&self, agent: &AgentRef, call_id: &str, answer: &AskUserQuestionAnswer) -> Result<bool, QuestionError> {
        let live = self.assert_live_root(agent)?;
        let Some(question) = self.continued(agent.as_ref()).into_iter().find(|item| item.call_id == call_id) else {
            return Ok(false);
        };
        let queued_error = || QuestionError::user("a reply is already queued for this question", "REPLY_QUEUED");
        if self.is_reserved(agent, call_id) || inbox_holds_reply(agent.as_ref(), call_id) {
            return Err(queued_error());
        }
        let answered: HashSet<&str> = answer.answers.iter().map(|item| item.id.as_str()).collect();
        if answered.len() != answer.answers.len()
            || question.questions.len() != answer.answers.len()
            || !question.questions.iter().all(|item| answered.contains(item.id.as_str()))
        {
            return Err(QuestionError::user(
                format!(
                    "the answer batch for {call_id} must name each of its {} questions exactly once",
                    question.questions.len()
                ),
                "BAD_ANSWER",
            ));
        }
        let text = json!({
            "kind": "answer_to_pending_question",
            "tool": "ask_user_question",
            "callId": call_id,
            "questions": question.questions,
            "answers": answer.answers,
        });
        let message_id = uuid::Uuid::new_v4().to_string();
        let message = json!({
            "source": {"kind": "user-question-reply", "callId": call_id, "outcome": "answered"},
            "content": [{"type": "text", "text": text.to_string()}],
            "role": "user",
            "id": message_id,
        });
        #[cfg(test)]
        {
            let hook = self.reserve_hook.lock().unwrap().clone();
            if let Some(hook) = hook {
                hook();
            }
        }
        // Reserve with one check-and-insert: of concurrent answerers, one wins.
        {
            let mut queued = self.queued.lock().unwrap();
            let calls = queued.entry(agent);
            if calls.contains_key(call_id) {
                return Err(queued_error());
            }
            calls.insert(call_id.to_owned(), QueuedReply { message_id: message_id.clone(), claimed_turn: None });
        }
        // Final eligibility, with the reservation published: a reply admitted
        // or queued since the first checks (its own reservation released
        // only after it landed in the log) is seen here.
        let still_continued = self.continued(agent.as_ref()).iter().any(|item| item.call_id == call_id);
        if !still_continued || inbox_holds_reply(agent.as_ref(), call_id) {
            self.release_reply(agent, call_id, &message_id);
            return if still_continued { Err(queued_error()) } else { Ok(false) };
        }
        let hook = self.steer_hook.lock().unwrap().clone();
        let steered = match hook {
            Some(hook) => hook(agent, message),
            None => steer(&live, message),
        };
        if let Err(error) = steered {
            self.release_reply(agent, call_id, &message_id);
            return Err(QuestionError::error("Error", error, None));
        }
        Ok(true)
    }

    /// Let one answer UI hold a live timed wait (`attachWait`). The
    /// receiver yields one remaining duration, or nothing once the wait ended.
    /// As in the original generator, the wait is looked up on the first
    /// `recv`, not here: a wait registered after this call is still found.
    pub fn attach_wait(&self, agent: &AgentRef, call_id: &str, signal: Signal) -> Result<WaitClaim, QuestionError> {
        self.assert_live_root(agent)?;
        let (waits, owner, call_id) = (self.waits.clone(), Arc::downgrade(agent), call_id.to_owned());
        Ok(WaitClaim::lookup(
            move || {
                let agent = owner.upgrade()?;
                wait_in(&waits.lock().unwrap(), &agent, &call_id)
            },
            signal,
        ))
    }

    fn wait_of(&self, agent: &AgentRef, call_id: &str) -> Option<Arc<TimedQuestionWait>> {
        wait_in(&self.waits.lock().unwrap(), agent, call_id)
    }

    /// Whether `agent` has a live foreground wait for `call_id`.
    pub fn has_wait(&self, agent: &AgentRef, call_id: &str) -> bool {
        self.wait_of(agent, call_id).is_some()
    }

    /// Foreground wait whose first settlement the Client decides
    /// (`askTimed`): the answer inside the window, otherwise pending.
    pub async fn ask_timed(
        &self,
        request: AskUserQuestionRequest,
        call_id: &str,
        timeout_ms: f64,
    ) -> Result<TimedUserQuestionResult, QuestionError> {
        if timeout_ms.fract() != 0.0 || !(1.0..=2_147_483_647.0).contains(&timeout_ms) {
            return Err(QuestionError::user("timeout must fit a positive platform timer", "BAD_TIMEOUT"));
        }
        let agent = request.agent.clone().ok_or_else(|| {
            QuestionError::user(
                "human interaction requires the exact live calling agent when an agent is supplied",
                "CALLER_NOT_LIVE",
            )
        })?;
        self.assert_live_root(&agent)?;
        let wait = {
            let mut waits = self.waits.lock().unwrap();
            if waits.closed {
                // Unload already closed every wait: this one starts closed.
                return Err(QuestionError::aborted(None));
            }
            if waits.entries.iter().any(|entry| entry.belongs_to(&agent, call_id)) {
                return Err(QuestionError::user("the question call already has a foreground wait", "DUPLICATE_WAIT"));
            }
            let wait = TimedQuestionWait::new(
                tokio::time::Instant::now() + std::time::Duration::from_millis(timeout_ms as u64),
                request.signal.clone(),
                QuestionError::user("ask_user_question timed out before the user answered", "ASK_TIMED_OUT"),
            );
            waits.entries.push(WaitEntry { agent: Arc::downgrade(&agent), call_id: call_id.to_owned(), wait: wait.clone() });
            wait
        };
        let _registration = WaitRegistration { waits: self.waits.clone(), wait: wait.clone() };
        let parent = request.signal.clone();
        let forwarded = AskUserQuestionRequest {
            signal: Some(wait.signal()),
            wait: Some(QuestionWait { call_id: call_id.to_owned(), timed: Some(true) }),
            ..request
        };
        let inner = match self.ask(forwarded).await {
            Ok(answer) => Ok(answer),
            Err(error) => Err(if let Some(reason) = {
                // The turn's abort listener runs synchronously in the
                // original; close the wait before reading its reason.
                if aborted(&parent) {
                    wait.close(QuestionError::aborted(None));
                }
                wait.reason()
            } {
                reason
            } else if error.is_user("NO_PROVIDER") {
                wait.done().await;
                wait.reason().unwrap_or(error)
            } else {
                error
            }),
        };
        let outcome = match inner {
            Ok(answer) => Ok(TimedUserQuestionResult::Answered(answer)),
            Err(error) if error.is_user("ASK_TIMED_OUT") => Ok(TimedUserQuestionResult::Pending { call_id: call_id.to_owned() }),
            Err(error) if wait.is_aborted() => Err(QuestionError::aborted(Some(error))),
            Err(error) => Err(error),
        };
        outcome
    }

    /// Ask the scoped answerer waterfall and wait for the user's answer (`ask`).
    pub async fn ask(&self, request: AskUserQuestionRequest) -> Result<AskUserQuestionAnswer, QuestionError> {
        if aborted(&request.signal) {
            return Err(QuestionError::aborted(None));
        }
        if request.questions.is_empty() {
            return Err(QuestionError::user("ask_user_question requires at least one question", "EMPTY_QUESTIONS"));
        }
        if let Some(agent) = &request.agent {
            self.assert_live_root(agent)?;
        }
        validate_intents(&request)?;
        let listeners = match &request.agent {
            Some(agent) => self.ctx.listeners_for::<UserQuestionRequestEvent>(&agent.id()),
            None => self.ctx.listeners::<UserQuestionRequestEvent>(),
        };
        let signal = request.signal.clone();
        let request = Arc::new(request);
        // A spawned task contains a panicking answerer, synchronous or not.
        let joined = tokio::spawn(async move { chain(listeners, request).await }).await;
        let error = match joined {
            Ok(Ok(answer)) => return Ok(answer),
            Ok(Err(error)) => error,
            Err(join) => QuestionError::error(
                "Error",
                if join.is_panic() { panic_text(join.into_panic()) } else { join.to_string() },
                None,
            ),
        };
        let restored = error.clone().restore();
        if restored.is_user_error() {
            return Err(restored);
        }
        if aborted(&signal) {
            return Err(QuestionError::aborted(Some(error)));
        }
        if restored.kind == FailureKind::Harness {
            return Err(restored);
        }
        let message = match error.kind {
            FailureKind::Value => DEFAULT_PROVIDER_FAILURE.to_owned(),
            _ => error.message.clone().unwrap_or_default(),
        };
        Err(QuestionError::user(message, "PROVIDER_ERROR").with_cause(error))
    }

    /// Close every foreground wait (the service's unload effect); later
    /// registrations are refused.
    fn close_waits(&self) {
        let waits = {
            let mut waits = self.waits.lock().unwrap();
            waits.closed = true;
            std::mem::take(&mut waits.entries)
        };
        for wait in waits.into_iter().map(|entry| entry.wait) {
            wait.close(QuestionError::aborted(None));
        }
    }
}

/// The intent checks of `ask`.
fn validate_intents(request: &AskUserQuestionRequest) -> Result<(), QuestionError> {
    let bad = |message: String| Err(QuestionError::user(message, "BAD_INTENT"));
    for question in &request.questions {
        let Some(intent) = &question.intent else { continue };
        let (kind, labels): (&str, Vec<&String>) = match intent {
            AskUserQuestionIntent::Approval { approve, reject, always, .. } => {
                ("approval", [Some(approve), Some(reject), always.as_ref()].into_iter().flatten().collect())
            }
            AskUserQuestionIntent::PlanReview { approve, .. } => ("plan-review", vec![approve]),
        };
        let options = question.options.as_deref().unwrap_or_default();
        if let Some(unoffered) = labels.iter().copied().find(|label| !options.iter().any(|option| &option.label == *label)) {
            let label = serde_json::to_string(unoffered).unwrap_or_default();
            return bad(match intent {
                AskUserQuestionIntent::PlanReview { approve, .. } => format!(
                    "question {} declares intent {kind} whose approve label {} names none of its options",
                    question.id,
                    serde_json::to_string(approve).unwrap_or_default()
                ),
                AskUserQuestionIntent::Approval { .. } => format!(
                    "question {} declares intent {kind} whose action label {label} names none of its options",
                    question.id
                ),
            });
        }
        if question.detail.is_none() {
            let detail = if kind == "approval" { "scope detail it requires" } else { "detail it reviews" };
            return bad(format!("question {} declares intent {kind} without the {detail}", question.id));
        }
        if kind == "approval" {
            if request.questions.len() != 1 {
                return bad(format!("approval presentation requires one question; received {}", request.questions.len()));
            }
            if question.multi_select == Some(true) {
                return bad(format!("approval question {} does not support multiSelect", question.id));
            }
            if request.wait.is_some() {
                return bad(format!("approval question {} requires a blocking request without wait", question.id));
            }
            let distinct: HashSet<&String> = labels.iter().copied().collect();
            if distinct.len() != labels.len() {
                return bad(format!(
                    "approval question {} requires distinct action labels; received {}",
                    question.id,
                    serde_json::to_string(&labels).unwrap_or_default()
                ));
            }
            if options.len() != labels.len() {
                return bad(format!(
                    "approval question {} requires {} options matching its actions; received {}",
                    question.id,
                    labels.len(),
                    options.len()
                ));
            }
        }
    }
    Ok(())
}

/// Whether the agent's pending inbox (`nextTurn`, `nextStep`) holds a
/// reply for `call_id`, replayed from its committed `agent/inbox/spliced`.
fn inbox_holds_reply(agent: &dyn AgentHandle, call_id: &str) -> bool {
    let mut next_step: Vec<Value> = Vec::new();
    let mut next_turn: Vec<Value> = Vec::new();
    for event in agent.snapshot_events(0, None) {
        if event["type"] != "agent/inbox/spliced" {
            continue;
        }
        let data = &event["data"];
        let queue = if data["target"] == "next-step" { &mut next_step } else { &mut next_turn };
        let start = (projection::js_count(&data["start"]).unwrap_or_default() as usize).min(queue.len());
        let count = (projection::js_count(&data["removedCount"]).unwrap_or_default() as usize).min(queue.len() - start);
        let inserted = data["inserted"].as_array().cloned().unwrap_or_default();
        queue.splice(start..start + count, inserted);
    }
    next_turn
        .iter()
        .chain(&next_step)
        .any(|message| message["source"]["kind"] == "user-question-reply" && message["source"]["callId"] == call_id)
}

/// `agent.steer(message)`: queue for the next step and wake the agent.
///
/// Known gap, spine ask 33: the original steers input that arrives during an
/// already-aborted activity into `next-turn` and latches the wake; the host
/// has no `steer` yet, so this always inserts into `next-step` and `wake`
/// is a no-op while the driver runs. Replace with the host's `Agent::steer`
/// when it lands (the `steer_hook` seam stays).
fn steer(agent: &Arc<Agent>, message: Value) -> Result<(), String> {
    agent.inject(message)?;
    agent.wake();
    Ok(())
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// Registers the projection while `sessionProjections` is present.
struct ProjectionBinding(Arc<UserQuestionService>);

impl Plugin for ProjectionBinding {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-user-questions#projection"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["sessionProjections"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let projections = ctx
            .get::<SessionProjections>("sessionProjections")
            .ok_or("sessionProjections is not available")?;
        let handle = projections.register(ctx, UserQuestionProjection)?;
        *self.0.projection.lock().unwrap() = Some(handle);
        let service = Arc::downgrade(&self.0);
        ctx.effect(move || {
            if let Some(service) = service.upgrade() {
                *service.projection.lock().unwrap() = None;
            }
        })?;
        Ok(())
    }
}

struct UserQuestionsPlugin;

impl Plugin for UserQuestionsPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let service = Arc::new(UserQuestionService::new(ctx));
        let owner = Arc::downgrade(&service);
        ctx.effect(move || {
            if let Some(service) = owner.upgrade() {
                service.close_waits();
            }
        })?;
        let claimed = Arc::downgrade(&service);
        ctx.on::<AgentInboxClaimed>(Arc::new(move |agent: &AgentRef, message: &Value, turn: u64| {
            if let Some(service) = claimed.upgrade() {
                service.on_claimed(agent, message, turn);
            }
        }))?;
        let discarded = Arc::downgrade(&service);
        ctx.on::<AgentInboxDiscarded>(Arc::new(move |agent: &AgentRef, message: &Value| {
            if let Some(service) = discarded.upgrade() {
                service.on_discarded(agent, message);
            }
        }))?;
        let observed = Arc::downgrade(&service);
        ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
            if let Some(service) = observed.upgrade() {
                service.on_session_event(agent, event);
            }
        }))?;
        ctx.plugin(Arc::new(ProjectionBinding(service.clone())), Value::Null, Default::default())?;
        ctx.provide("userQuestions", service, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(UserQuestionsPlugin)
}
