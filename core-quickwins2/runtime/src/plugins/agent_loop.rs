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
    pre_step_chain, AgentAssistantStream, AgentCreated, AgentDisposed, AgentError,
    AgentInboxClaimed, AgentInboxDiscarded, AgentInboxInserted, AgentMeta, AgentOptions,
    AgentPreStep, AgentRequestError, AgentSetup, AgentStatus, AgentTurnStopping,
    CreateAgentOptions, ModelSelection, PreStep, PreStepDecision, PreStepNext, RequestError,
    RequestErrorAction, ResumeAgentOptions, SessionEvent, SessionStartSource,
};
use crate::plugin_host::registries::llm::{GenerateOptions, Llm};
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{aborted, AgentHandle, AgentRef, AgentStatusKind, Signal};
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
use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

fn settlement(error: impl std::fmt::Display) -> AttemptFailure {
    AttemptFailure::Settlement(error.to_string())
}

/// The terminal provider failure with every recorded fact
/// (`LlmError.fromFailure`).
fn provider_failure(failure: &Value) -> ProviderFailure {
    let mut terminal = ProviderFailure::new(
        failure["code"].as_str().unwrap_or("UNKNOWN"),
        failure["message"].as_str().unwrap_or("model call failed"),
    );
    terminal.status = failure["status"].as_u64().map(|status| status as u16);
    terminal.request_id = failure["requestId"].as_str().map(str::to_owned);
    terminal.provider_retry_after_ms = failure["providerRetryAfterMs"].as_f64();
    terminal.offload_images = failure["offloadImages"].as_u64();
    terminal
}

fn canceled() -> AttemptFailure {
    AttemptFailure::Provider(ProviderFailure::new("ABORTED", "Agent turn canceled"))
}

fn inbox_message(value: &Value) -> Result<InboxMessage, String> {
    InboxMessage::from_json(to_raw_value(value).map_err(|error| error.to_string())?)
}

/// The agent's activity (`phase`): whether a driver runs, and whether a
/// wake arrived while it ran.
#[derive(Default)]
struct Activity {
    running: bool,
    /// A wake latched during the activity (`wakeRequested`).
    wake_requested: bool,
    /// Counts activities; a cancellation reaches only the current one.
    generation: u64,
    /// The driver ended and is publishing its `idle` status: a wake waits
    /// for that publication (`deferred_wake`) instead of starting a driver
    /// whose `running` could precede the stale `idle`.
    settling: bool,
    /// A wake that arrived while settling; it starts the next driver.
    deferred_wake: bool,
    /// The activity is a maintenance task (`runMaintenance`): status stays
    /// `idle`, and waking input is latched until it settles.
    maintenance: bool,
}

/// Poll a future with its panics turned into an error.
struct CatchUnwind<F>(F);
impl<F: std::future::Future + Unpin> std::future::Future for CatchUnwind<F> {
    type Output = Result<F::Output, ()>;
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let inner = &mut self.0;
        match catch_unwind(AssertUnwindSafe(|| std::pin::Pin::new(inner).poll(cx))) {
            Ok(std::task::Poll::Ready(value)) => std::task::Poll::Ready(Ok(value)),
            Ok(std::task::Poll::Pending) => std::task::Poll::Pending,
            Err(_) => std::task::Poll::Ready(Err(())),
        }
    }
}

/// Run one observer with its panic contained and reported.
fn contained(ctx: &Context, what: &str, call: impl FnOnce()) {
    if catch_unwind(AssertUnwindSafe(call)).is_err() {
        ctx.warn(format!("{what} listener panicked"));
    }
}

pub struct Agent {
    me: Weak<Agent>,
    /// The `agents` service that created this agent: only it disposes it
    /// (the disposer is a capability of its registry).
    owner: Weak<Agents>,
    /// The `agents` service context.
    ctx: Context,
    /// This agent's own fiber: receiver-scoped listeners and effects.
    scope: Context,
    id: String,
    header: Value,
    source: Mutex<SessionStartSource>,
    session: Arc<BufferedSessionEvents>,
    observed: Mutex<Observed>,
    /// `agent.options`: the route fallback until a selection is recorded.
    options: Mutex<AgentOptions>,
    /// Registered and visible through `agents.get/list` (after setup).
    listed: std::sync::atomic::AtomicBool,
    request: Mutex<crate::step_request::RequestState>,
    /// This instance logged its own `request/header` (`requestHeaderLogged`):
    /// later steps seed their controls from it, not from the options.
    header_logged: std::sync::atomic::AtomicBool,
    /// The entered pre-step decision's `startsRequestSeries`: the step's
    /// first request attempt starts a new request series.
    starts_series: std::sync::atomic::AtomicBool,
    projection: Mutex<crate::runtime_context::Projection>,
    /// The entries the current model step declared (`ToolStep.capture` in
    /// preStep): its model request lists them and its calls run only them.
    tool_step: Mutex<Option<Arc<crate::plugin_host::registries::tools::ToolStep>>>,
    /// The current activity (`phase`): wake, cancel and disposal change it
    /// under this lock.
    running: Mutex<Activity>,
    idle: watch::Sender<bool>,
    shutdown: watch::Sender<bool>,
    /// The current run's cancel signal; reset when a run starts.
    caller: watch::Sender<bool>,
    /// The same cancellation as an `AbortSignal` (`phase.abort`): aborted
    /// together with `caller`, replaced with it by [`Agent::rearm`].
    caller_abort: Mutex<crate::plugins::shell::signal::AbortController>,
    /// The boolean view tool calls receive (`exec.signal`): one channel per
    /// activity, fired with `caller`, so a receiver identifies its activity
    /// ([`AgentHandle::activity_signal`]) and a later activity's cancel
    /// never reaches an earlier activity's calls (the original's per-turn
    /// controller).
    activity: Mutex<watch::Sender<bool>>,
    /// Earlier activities' channels still held by a receiver: kept, so those
    /// receivers stay open (never firing again) instead of reading as closed.
    retired: Mutex<Vec<watch::Sender<bool>>>,
    cancel_reason: CancelReason,
    /// The memoized teardown every disposing owner awaits (`Some` once
    /// started; the value is the result once settled).
    teardown: Mutex<Option<watch::Receiver<Option<Result<(), String>>>>>,
    /// `agent/created` listeners are running (`publication`): teardown
    /// waits for them before it releases the Session.
    publication: watch::Sender<bool>,
    /// `agent/created` completed: disposal then discards queued input.
    ready: std::sync::atomic::AtomicBool,
    /// Signaled whenever a delivery loop ends.
    drained: tokio::sync::Notify,
    /// Model attempts started in this agent lifecycle (`attemptId` suffix).
    attempts: std::sync::atomic::AtomicU64,
    /// Last `agent/assistant-stream` frame revision of this lifecycle.
    stream_revision: std::sync::atomic::AtomicU64,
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
        // Observers are selected before the rows are read (upstream
        // collects callbacks before commit): a notice keeps its snapshot.
        let snapshot = Arc::new(Snapshot {
            invocation: crate::plugin_host::Invocation::current(),
            event: self.listeners::<SessionEvent>(),
            inserted: self.listeners::<AgentInboxInserted>(),
            claimed: self.listeners::<AgentInboxClaimed>(),
            discarded: self.listeners::<AgentInboxDiscarded>(),
        });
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
            if event["type"] == "session/end-seed" && event["data"]["inherited"] == true {
                observed.inherited = seq as u64;
            }
            let event = Arc::new(event);
            observed.fold_model(&event);
            observed.fold(&event);
            observed.events.push(event);
        }
        observed.release_claims();
        let staged: Vec<Notice> = observed.pending.drain(..).collect();
        observed
            .queue
            .extend(staged.into_iter().map(|notice| (notice, snapshot.clone())));
    }

    /// Mark everything read so far as delivered (events of announcement and
    /// of a restored log are not notified).
    fn sync_silently(&self) {
        self.sync();
        self.observed.lock().unwrap().queue.clear();
    }

    /// Observe new rows and deliver their notifications in log order. A
    /// nested call (an observer appended) only queues: the outer delivery
    /// loop reaches the new rows after the ones already queued.
    pub fn pump(&self) {
        crate::debug_assert_host_thread!();
        self.sync();
        {
            let mut observed = self.observed.lock().unwrap();
            if observed.delivering || observed.queue.is_empty() {
                return;
            }
            observed.delivering = true;
        }
        let agent = self.handle();
        loop {
            let notice = {
                let mut observed = self.observed.lock().unwrap();
                match observed.queue.pop_front() {
                    Some(notice) => notice,
                    None => {
                        observed.delivering = false;
                        drop(observed);
                        self.drained.notify_waiters();
                        break;
                    }
                }
            };
            let invocation = notice.1.invocation;
            crate::plugin_host::Invocation::sync_scope(invocation, || self.deliver(&agent, notice));
            self.sync();
        }
    }

    fn deliver(&self, agent: &AgentRef, (notice, snapshot): (Notice, Arc<Snapshot>)) {
        crate::debug_assert_host_thread!();
        match notice {
            Notice::Event(event) => {
                self.observed.lock().unwrap().publishing = Some(std::thread::current().id());
                for listener in &snapshot.event {
                    contained(&self.ctx, SessionEvent::NAME, || listener(agent, &event));
                }
                self.observed.lock().unwrap().publishing = None;
            }
            Notice::Inserted(message) => {
                for listener in &snapshot.inserted {
                    contained(&self.ctx, AgentInboxInserted::NAME, || {
                        listener(agent, &message)
                    });
                }
            }
            Notice::Claimed(message, turn) => {
                for listener in &snapshot.claimed {
                    contained(&self.ctx, AgentInboxClaimed::NAME, || {
                        listener(agent, &message, turn)
                    });
                }
            }
            Notice::Discarded(message) => {
                for listener in &snapshot.discarded {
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

    /// `agent.runMaintenance(job)`: claim the true idle phase for one
    /// non-turn task. Waking input received meanwhile stays queued (latched)
    /// and starts a driver once the task settles; `cancel` aborts the
    /// task's signal; status stays `idle`; `when_idle` follows the task and
    /// any work released behind it. Fails at once if the agent already has
    /// active work.
    pub async fn run_maintenance<T, F, Fut>(&self, job: F) -> Result<T, String>
    where
        F: FnOnce(Signal) -> Fut,
        Fut: std::future::Future<Output = Result<T, String>>,
    {
        {
            let mut activity = self.running.lock().unwrap();
            if activity.running || activity.settling {
                return Err(format!("agent \"{}\" already has active work", self.id));
            }
            activity.running = true;
            activity.maintenance = true;
            activity.wake_requested = false;
            activity.generation += 1;
            self.idle.send_replace(false);
            self.rearm();
        }
        // Settle the phase even if the task panics or is dropped.
        struct Settle<'a>(&'a Agent);
        impl Drop for Settle<'_> {
            fn drop(&mut self) {
                self.0.end_maintenance();
            }
        }
        let _settle = Settle(self);
        job(self.caller.subscribe()).await
    }

    fn end_maintenance(&self) {
        let restart = {
            let mut activity = self.running.lock().unwrap();
            let pending = self
                .session
                .inbox()
                .map(|inbox| inbox.has_pending())
                .unwrap_or(false);
            let disposed = matches!(
                *self.cancel_reason.lock().unwrap(),
                Some(CancelCause::Disposed)
            ) || *self.shutdown.borrow();
            let restart = activity.wake_requested && pending && !disposed;
            activity.running = false;
            activity.maintenance = false;
            activity.wake_requested = false;
            if !restart {
                self.idle.send_replace(true);
            }
            restart
        };
        if restart {
            self.wake();
            // A wake that lost the race to another starter still resolves.
            if !self.running.lock().unwrap().running {
                self.idle.send_replace(true);
            }
        }
    }

    /// Append one event only while the log holds exactly `expected` events
    /// (check and write atomic under the Session's commit lock).
    pub fn append_if_seq(
        &self,
        expected: u64,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<Option<u64>, String> {
        self.refuse_reentry()?;
        let input = SessionEventInput {
            event_type: kind.into(),
            data: to_raw_value(&data).map_err(|error| error.to_string())?,
            source_event_seqs,
            surface_op: surface_append.then_some(SessionSurfaceOperation::Append),
        };
        let Some(committed) = self.session.append_if_len(expected as usize, vec![input])? else {
            return Ok(None);
        };
        let seq = committed
            .first()
            .and_then(|raw| serde_json::from_str::<Value>(raw.get()).ok())
            .and_then(|event| event["seq"].as_u64())
            .ok_or("appended event has no sequence")?;
        self.pump();
        Ok(Some(seq))
    }

    /// `agent/assistant-stream`: one live attempt frame; `body` is the frame
    /// without its `revision`, which is allocated here.
    fn emit_frame(&self, mut body: Map<String, Value>) {
        crate::debug_assert_host_thread!();
        use std::sync::atomic::Ordering;
        let revision = self.stream_revision.fetch_add(1, Ordering::SeqCst) + 1;
        body.insert("revision".into(), revision.into());
        let frame = Value::Object(body);
        let agent = self.handle();
        for listener in self.listeners::<AgentAssistantStream>() {
            contained(&self.ctx, AgentAssistantStream::NAME, || {
                listener(&agent, &frame)
            });
        }
    }

    /// Open a live attempt: allocate its id and publish `start`.
    fn start_frames(&self, turn: u64, step: u64) -> LiveFrames {
        use std::sync::atomic::Ordering;
        let n = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;
        let live = LiveFrames {
            attempt_id: format!("{}:{n}", self.id),
            index: 0,
        };
        let mut body = Map::new();
        body.insert("type".into(), "start".into());
        body.insert("attemptId".into(), live.attempt_id.clone().into());
        body.insert("turn".into(), turn.into());
        body.insert("step".into(), step.into());
        self.emit_frame(body);
        live
    }

    /// Publish one delivered chunk with the time the durable stream records.
    fn chunk_frame(&self, live: &mut LiveFrames, time: i64, chunk: &Value) {
        let mut body = Map::new();
        body.insert("type".into(), "chunk".into());
        body.insert("attemptId".into(), live.attempt_id.clone().into());
        body.insert("index".into(), live.index.into());
        body.insert("time".into(), time.into());
        body.insert("chunk".into(), chunk.clone());
        live.index += 1;
        self.emit_frame(body);
    }

    /// Publish the attempt's terminal frame: the committed settlement event,
    /// or abandonment when none could be committed.
    fn end_frame(&self, live: &LiveFrames, committed: Option<(&str, u64)>) {
        let mut body = Map::new();
        body.insert("type".into(), "end".into());
        body.insert("attemptId".into(), live.attempt_id.clone().into());
        body.insert("index".into(), live.index.into());
        body.insert(
            "outcome".into(),
            match committed {
                Some((event_type, seq)) => {
                    json!({"kind": "committed", "eventType": event_type, "seq": seq})
                }
                None => json!({"kind": "abandoned"}),
            },
        );
        self.emit_frame(body);
    }

    /// Commit an attempt's settlement event, then publish its `end` frame
    /// (abandoned when the append is rejected).
    fn settle_frames(
        &self,
        live: &LiveFrames,
        event_type: &str,
        appended: Result<u64, String>,
    ) -> Result<u64, String> {
        match appended {
            Ok(seq) => {
                self.end_frame(live, Some((event_type, seq)));
                Ok(seq)
            }
            Err(error) => {
                self.end_frame(live, None);
                Err(error)
            }
        }
    }

    fn set_status(&self, status: AgentStatusKind) {
        crate::debug_assert_host_thread!();
        let agent = self.handle();
        for listener in self.listeners::<AgentStatus>() {
            contained(&self.ctx, AgentStatus::NAME, || {
                listener(&agent, status.as_str())
            });
        }
    }

    fn refuse_reentry(&self) -> Result<(), String> {
        if self.publishing_on_current_thread() {
            Err("session append cannot reenter while another append is being published".into())
        } else {
            Ok(())
        }
    }

    /// Queue input and wake the loop (`agent.send`). Waking input received
    /// while the current activity is already aborted cannot join it, so it
    /// starts the next turn.
    fn send(&self, message: Value, target: InboxTarget, wakeup: bool) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        self.refuse_reentry()?;
        let message = inbox_message(&message)?;
        let target = {
            let activity = self.running.lock().unwrap();
            if wakeup && activity.running && *self.caller.borrow() {
                InboxTarget::NextTurn
            } else {
                target
            }
        };
        self.session.append_inbox(target, message)?;
        self.pump();
        if wakeup {
            self.wake();
        }
        Ok(())
    }

    /// Queue a user message for the next turn and run the loop (`agent.followup`).
    pub fn followup(&self, message: Value) -> Result<(), String> {
        self.send(message, InboxTarget::NextTurn, true)
    }

    /// Queue a message for the next step and run the loop (`agent.steer`).
    pub fn steer(&self, message: Value) -> Result<(), String> {
        self.send(message, InboxTarget::NextStep, true)
    }

    /// Edit, remove or steer one queued inbox item (session-controller
    /// `updateQueue`: `inbox.replace`, `inbox.remove`, and `inbox.remove` +
    /// `steer` as one durable change). Steering needs a next-turn item and a
    /// running Agent; it lands where `steer` would deliver now and wakes the
    /// loop. Returns the owner request (`rpcId`) of a removed owner prompt.
    pub(crate) fn update_queue(
        &self,
        id: &WireText,
        action: &crate::live_agents::QueueAction,
    ) -> Result<Option<WireText>, crate::session_inbox::QueueError> {
        use crate::live_agents::QueueAction;
        use crate::session_inbox::{QueueChange, QueueError};
        crate::debug_assert_host_thread!();
        self.refuse_reentry().map_err(QueueError::Storage)?;
        let parts;
        let change = match action {
            QueueAction::Edit { content } => {
                parts = content.iter().map(Box::as_ref).collect::<Vec<_>>();
                QueueChange::Edit(&parts)
            }
            QueueAction::Remove => QueueChange::Remove,
            QueueAction::Steer => {
                let running = AgentHandle::status(self) == AgentStatusKind::Running;
                // As `send`: waking input cannot join an aborted activity.
                let aborted = self.running.lock().unwrap().running && *self.caller.borrow();
                QueueChange::Steer {
                    running,
                    destination: if aborted { InboxTarget::NextTurn } else { InboxTarget::NextStep },
                }
            }
        };
        let removed = self.session.update_queue(id, change)?;
        self.pump();
        if matches!(action, QueueAction::Steer) {
            self.wake();
        }
        Ok(removed)
    }

    /// Whether a queued inbox item `id` is still pending.
    pub fn has_queued(&self, id: &WireText) -> Result<bool, String> {
        let inbox = self.session.inbox()?;
        Ok([InboxTarget::NextTurn, InboxTarget::NextStep]
            .into_iter()
            .any(|target| inbox.queue(target).iter().any(|message| message.id() == id)))
    }

    /// Start the loop unless it is running; a running activity latches the
    /// wake, so its driver restarts once it ends with input pending. The
    /// shutdown check and arming happen under the activity lock.
    pub fn wake(&self) {
        crate::debug_assert_host_thread!();
        {
            let mut activity = self.running.lock().unwrap();
            if *self.shutdown.borrow() {
                return;
            }
            if activity.settling {
                activity.deferred_wake = true;
                return;
            }
            if activity.running {
                // A live driver claims queued work itself; only an aborted
                // activity (or maintenance) latches the wake for replay.
                if *self.caller.borrow() || activity.maintenance {
                    activity.wake_requested = true;
                }
                return;
            }
            activity.running = true;
            activity.wake_requested = false;
            activity.generation += 1;
            self.idle.send_replace(false);
            self.rearm();
        }
        self.set_status(AgentStatusKind::Running);
        let agent = self.me.upgrade().expect("live agent");
        // The driver keeps the waker's invocation and runs as its own
        // agent (`agents.withInitiator(this, kick)`, agent.ts:252).
        crate::plugin_host::Invocation::spawn(async move {
            let id = agent.id.clone();
            crate::plugin_host::Initiator::with(&id, agent.drive()).await
        });
    }

    /// A fresh cancel signal for the next run (call under the activity lock).
    fn rearm(&self) {
        *self.cancel_reason.lock().unwrap() = None;
        *self.caller_abort.lock().unwrap() = Default::default();
        let previous = std::mem::replace(&mut *self.activity.lock().unwrap(), watch::channel(false).0);
        let mut retired = self.retired.lock().unwrap();
        retired.retain(|sender| sender.receiver_count() > 0);
        if previous.receiver_count() > 0 {
            retired.push(previous);
        }
        drop(retired);
        self.caller.send_replace(false);
    }

    /// The current activity's cancellation for its tool calls (`exec.signal`).
    pub(crate) fn tool_signal(&self) -> crate::plugin_host::registries::Signal {
        self.activity.lock().unwrap().subscribe()
    }

    /// Fire the current activity's cancellation: its `AbortSignal` (and the
    /// signals fused from it) within this call, then the boolean view.
    fn fire_caller(&self, cause: &CancelCause) {
        let reason = crate::plugins::shell::signal::AbortReason::Other(format!("agent canceled: {cause:?}"));
        self.caller_abort.lock().unwrap().abort(reason);
        self.activity.lock().unwrap().send_replace(true);
        self.caller.send_replace(true);
    }

    /// Abort the current activity with `cause` under the activity lock; the
    /// first cause of an activity wins.
    fn abort_activity(&self, activity: &mut Activity, cause: CancelCause, keep_inbox: bool) {
        if !keep_inbox {
            activity.wake_requested = false;
        }
        if activity.running {
            let mut reason = self.cancel_reason.lock().unwrap();
            if reason.is_none() {
                *reason = Some(cause.clone());
            }
            drop(reason);
            self.fire_caller(&cause);
        }
    }

    /// Cancel admitted work with `cause` (`agent.cancel`); unless
    /// `keep_inbox`, queued input is discarded too, from the same activity
    /// the cancellation reaches. Idle agents only lose their queue.
    pub fn cancel(&self, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        if !keep_inbox {
            self.refuse_reentry()?;
        }
        let cleared = {
            let mut activity = self.running.lock().unwrap();
            let cleared = if keep_inbox {
                Ok(())
            } else {
                self.session.clear_inbox()
            };
            self.abort_activity(&mut activity, cause, keep_inbox);
            cleared
        };
        self.pump();
        cleared
    }

    /// Why the current activity was canceled, once it was (the reason its
    /// signal carries).
    pub fn cancel_cause(&self) -> Option<CancelCause> {
        if !*self.caller.borrow() {
            return None;
        }
        Some(
            self.cancel_reason
                .lock()
                .unwrap()
                .clone()
                .unwrap_or(CancelCause::User),
        )
    }

    /// Resolve once the loop is idle, following any activity that replaced
    /// the one that ended.
    pub async fn when_idle(&self) {
        crate::debug_assert_host_thread!();
        let mut idle = self.idle.subscribe();
        loop {
            if idle.wait_for(|idle| *idle).await.is_err() {
                return;
            }
            if !self.running.lock().unwrap().running {
                return;
            }
            if idle.changed().await.is_err() {
                return;
            }
        }
    }

    /// Tear the agent down once, whoever asks (`teardown`): wait for
    /// `agent/created` publication, cancel with cause `disposed` (clearing
    /// the queue of a published agent), wait for the loop, end the scope
    /// with its cleanups awaited, close the Session writer, then leave the
    /// registry and fire `agent/disposed`. Every caller gets the result.
    async fn teardown(self: &Arc<Self>, agents: Arc<Agents>) -> Result<(), String> {
        let mut done = {
            let mut slot = self.teardown.lock().unwrap();
            match &*slot {
                Some(done) => done.clone(),
                None => {
                    let (sender, done) = watch::channel(None);
                    *slot = Some(done.clone());
                    let agent = self.clone();
                    crate::plugin_host::Invocation::spawn(async move {
                        let result = agent.run_teardown(&agents).await;
                        sender.send_replace(Some(result));
                    });
                    done
                }
            }
        };
        let settled = done
            .wait_for(|result| result.is_some())
            .await
            .map_err(|_| "agent teardown was abandoned".to_owned())?;
        settled.clone().unwrap_or(Ok(()))
    }

    /// Whether teardown started (`abort.signal.aborted` of the lifecycle).
    fn disposing(&self) -> bool {
        self.teardown.lock().unwrap().is_some()
    }

    /// Deliver queued notices and wait until no delivery loop runs on any
    /// thread, so listeners are not released underneath one.
    async fn drain(&self) {
        loop {
            let drained = self.drained.notified();
            tokio::pin!(drained);
            drained.as_mut().enable();
            self.pump();
            {
                let observed = self.observed.lock().unwrap();
                if !observed.delivering && observed.queue.is_empty() {
                    return;
                }
            }
            drained.await;
        }
    }

    async fn run_teardown(self: &Arc<Self>, agents: &Agents) -> Result<(), String> {
        let ready = self.ready.load(std::sync::atomic::Ordering::SeqCst);
        let mut failures = Vec::new();
        let mut publication = self.publication.subscribe();
        let _ = publication.wait_for(|running| !*running).await;
        {
            let mut activity = self.running.lock().unwrap();
            self.shutdown.send_replace(true);
            if ready {
                if let Err(error) = self.session.clear_inbox() {
                    failures.push(error);
                }
            }
            self.abort_activity(&mut activity, CancelCause::Disposed, !ready);
            // An idle agent has no activity to abort; its signal still fires.
            self.fire_caller(&CancelCause::Disposed);
        }
        self.when_idle().await;
        self.drain().await;
        self.scope.fiber().stop_and_settle(&self.scope).await;
        self.drain().await;
        // Pinned index.ts:530: close the stored handle, then detach the Agent
        // (`agent/disposed` listeners still find the Session bound and read
        // its final log), then detach the Session (`session/disposed`).
        if let Err(error) = agents.persistence.close_writer(&self.session).await {
            failures.push(error);
        }
        agents
            .agents
            .lock()
            .unwrap()
            .retain(|live| !std::ptr::eq(Arc::as_ptr(live), Arc::as_ptr(self)));
        let handle = self.handle();
        for listener in agents.ctx.listeners_for::<AgentDisposed>(&self.id) {
            contained(&agents.ctx, AgentDisposed::NAME, || listener(&handle));
        }
        agents.persistence.release(&self.session);
        if failures.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "agent \"{}\" disposal failed: {}",
                self.id,
                failures.join("; ")
            ))
        }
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
            // The activity ends (`kick`'s finally): publish `idle` first,
            // then replay a latched wake (only with input still pending, so
            // input returned by a cancel stays queued) or a wake that arrived
            // meanwhile; the activity resolves only after both.
            let latched = {
                let mut activity = self.running.lock().unwrap();
                let pending = self
                    .session
                    .inbox()
                    .map(|inbox| inbox.has_pending())
                    .unwrap_or(false);
                let latched = activity.wake_requested && pending;
                activity.wake_requested = false;
                activity.settling = true;
                latched
            };
            self.set_status(AgentStatusKind::Idle);
            let restart = {
                let mut activity = self.running.lock().unwrap();
                activity.settling = false;
                let restart = (latched || activity.deferred_wake) && !*self.shutdown.borrow();
                activity.deferred_wake = false;
                if restart {
                    activity.generation += 1;
                    self.rearm();
                } else {
                    activity.running = false;
                    self.idle.send_replace(true);
                }
                restart
            };
            if !restart {
                break;
            }
            self.set_status(AgentStatusKind::Running);
        }
    }

    /// The route the next request uses (`agent.model.current()`).
    fn route(&self) -> (String, String) {
        self.current_selection()
            .map(|selection| (selection.provider, selection.model))
            .unwrap_or_default()
    }

    /// `agent.model.current()`: the recorded selection (pending, else last
    /// used), else the options' route.
    pub fn current_selection(&self) -> Option<ModelSelection> {
        self.sync();
        let recorded = {
            let observed = self.observed.lock().unwrap();
            observed
                .model_pending
                .clone()
                .or_else(|| observed.model_last_used.clone())
        };
        if recorded.is_some() {
            return recorded;
        }
        let options = self.options.lock().unwrap();
        match (&options.provider, &options.model) {
            (Some(provider), Some(model)) if !provider.is_empty() && !model.is_empty() => {
                Some(ModelSelection {
                    provider: provider.clone(),
                    model: model.clone(),
                    reasoning_effort: options.reasoning_effort.clone(),
                })
            }
            _ => None,
        }
    }

    /// `agent.model.select(selection)`: append `model/selection` unless it
    /// equals the recorded one.
    pub fn select_model(&self, selection: &ModelSelection) -> Result<(), String> {
        self.sync();
        let recorded = {
            let observed = self.observed.lock().unwrap();
            observed
                .model_pending
                .clone()
                .or_else(|| observed.model_last_used.clone())
        };
        if recorded.as_ref() == Some(selection) {
            return Ok(());
        }
        let data = serde_json::to_value(selection).map_err(|error| error.to_string())?;
        self.append("model/selection", data, None, false).map(drop)
    }

    /// `prepareRequest`'s seed: the options' maxTokens until this instance
    /// logged a header, then the persisted header's, unless the model filled
    /// it (`requestProposal`).
    fn proposed_max_tokens(&self) -> Result<Option<u64>, String> {
        if !self.header_logged.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(self.options.lock().unwrap().max_tokens);
        }
        let Some(raw) = self.session.request_header()? else {
            return Ok(self.options.lock().unwrap().max_tokens);
        };
        let header: Value = serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
        if header["adapterDefaults"]["maxTokens"] == true {
            return Ok(None);
        }
        Ok(header["config"]["maxTokens"].as_u64())
    }

    fn assemble_context(&self) -> AssembleContext {
        let (provider, model) = self.route();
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
        // `ToolStep.capture` before the assembly, whose sections read it.
        let tool_step = match self.ctx.get::<Tools>("tools") {
            Some(tools) => Some(tools.capture_step(&self.id).map_err(settlement)?),
            None => None,
        };
        *self.tool_step.lock().unwrap() = tool_step.clone();
        let context = self.assemble_context();
        let assembly = match self.ctx.get::<SystemPrompt>("systemPrompt") {
            Some(prompt) => {
                let admitted = self.session.admitted_system_sections().map_err(settlement)?;
                Some(
                    crate::plugin_host::registries::tools::assemble_for_step(tool_step, || {
                        prompt.assemble_admitted(&context, Some(&admitted))
                    })
                    .map_err(settlement)?,
                )
            }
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
            starts_request_series: Default::default(),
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
        let decision = pre_step_chain(self.listeners::<AgentPreStep>(), input.clone(), inner)
            .await
            .map_err(settlement)?;
        self.pump();
        if self.cancelled() {
            return Err(canceled());
        }
        let PreStepDecision::Enter { messages } = decision else {
            return Ok(StepAdmission::Blocked);
        };
        self.starts_series.store(
            input.starts_request_series.load(std::sync::atomic::Ordering::SeqCst),
            std::sync::atomic::Ordering::SeqCst,
        );
        let messages = messages
            .iter()
            .map(inbox_message)
            .collect::<Result<Vec<_>, _>>()
            .map_err(settlement)?;
        let system_prompt = assembly
            .map(|assembly| crate::system_prompt::Presentation::from_admission(assembly.admission));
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

    fn append_attempt(&self, turn: u64, step: u64, attempt: &mut Attempt) -> Result<u64, String> {
        let stream = attempt.records()?;
        self.append(
            "assistant/attempt",
            json!({"turn": turn, "step": step, "stream": stream}),
            None,
            false,
        )
    }

    async fn run_step(
        self: Arc<Self>,
        turn: u64,
        step: u64,
    ) -> Result<StepProgress, AttemptFailure> {
        self.pump();
        // Only the step's first attempt starts a request series
        // (`firstAttempt && decision.startsRequestSeries`).
        let mut starts_series = self.starts_series.swap(false, std::sync::atomic::Ordering::SeqCst);
        // One attempt per iteration; `agent/request-error` may ask for
        // another, which prepares its call (model info, tools, config) anew.
        loop {
            let (provider, model) = self.route();
            let llm = self
                .ctx
                .get::<Llm>("llm")
                .ok_or_else(|| settlement("the llm service is unavailable"))?;
            // The step's declarations, by name (the request order).
            let tool_step = self.tool_step.lock().unwrap().clone();
            let mut definitions = match &tool_step {
                Some(step) => step.definitions(),
                None => self
                    .ctx
                    .get::<Tools>("tools")
                    .map(|tools| tools.definitions_for(&self.id))
                    .unwrap_or_default(),
            };
            definitions.sort_by(|a, b| a.name.cmp(&b.name));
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
            // `prepareRequest`: the selection's effort and the options'
            // maxTokens, resolved against the model (`prepareCall`), which
            // fills the adapter defaults and marks them (`adapterDefaults`).
            let proposed = crate::plugin_host::registries::llm::CallConfig {
                provider: provider.clone(),
                model: model.clone(),
                reasoning_effort: self
                    .current_selection()
                    .filter(|selection| selection.provider == provider && selection.model == model)
                    .and_then(|selection| selection.reasoning_effort),
                max_tokens: self.proposed_max_tokens().map_err(settlement)?,
            };
            let (call, adapter_defaults) = match llm.resolve_call_config(&proposed, &self.caller.subscribe()) {
                Ok(resolved) => {
                    let mut marked = Map::new();
                    if proposed.reasoning_effort.is_none() && resolved.reasoning_effort.is_some() {
                        marked.insert("reasoningEffort".into(), true.into());
                    }
                    if proposed.max_tokens.is_none() && resolved.max_tokens.is_some() {
                        marked.insert("maxTokens".into(), true.into());
                    }
                    (resolved, Value::Object(marked))
                }
                // Middleware may serve an unregistered route.
                Err(failure) if failure.code == "NO_ADAPTER" => (
                    proposed,
                    if info.defaults.is_object() { info.defaults.clone() } else { json!({}) },
                ),
                Err(failure) if failure.code == "ABORTED" => return Err(canceled()),
                Err(failure) => return Err(settlement(failure)),
            };
            let mut call_json = Map::new();
            call_json.insert("provider".into(), provider.clone().into());
            call_json.insert("model".into(), model.clone().into());
            if let Some(effort) = &call.reasoning_effort {
                call_json.insert("reasoningEffort".into(), effort.clone().into());
            }
            if let Some(max_tokens) = call.max_tokens {
                call_json.insert("maxTokens".into(), max_tokens.into());
            }
            let config: T_LlmCallConfig =
                serde_json::from_value(Value::Object(call_json.clone())).map_err(settlement)?;
            let defaults: T_LlmCallConfigAdapterDefaults =
                serde_json::from_value(adapter_defaults).map_err(settlement)?;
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
                starts_series: std::mem::take(&mut starts_series),
            };
            let tools: Vec<Value> = definitions.iter().map(|tool| tool.to_json()).collect();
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
                self.header_logged.store(true, std::sync::atomic::Ordering::SeqCst);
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
                body: {
                    // `{...header.config, messages, tools, sessionId}`.
                    let mut body = call_json;
                    body.insert("messages".into(), messages.into());
                    body.insert("tools".into(), tools.into());
                    body.insert("sessionId".into(), self.id.clone().into());
                    Value::Object(body)
                },
                session_id: self.id.clone(),
                signal: self.caller.subscribe(),
            };
            let mut stream = llm.stream(&self.ctx, options);
            self.pump();
            // An activity aborted before the attempt starts settles nothing
            // (`signal.throwIfAborted()` before `live.start()`).
            if self.cancelled() {
                drop(stream);
                return Err(canceled());
            }
            let mut attempt = Attempt::default();
            let mut live = self.start_frames(turn, step);
            loop {
                let next = tokio::select! {
                    biased;
                    _ = aborted(&mut shutdown) => None,
                    _ = aborted(&mut caller) => None,
                    next = stream.next() => next,
                };
                self.pump();
                let Some(chunk) = next else { break };
                let time = super::now_ms();
                let pushed = match crate::plugin_host::registries::llm::thrown_error(&chunk) {
                    // Thrown out of the stream: no finish, no request-error.
                    Some(error) => Err(error),
                    None => attempt.push(time, &chunk),
                };
                if pushed.is_ok() {
                    self.chunk_frame(&mut live, time, &chunk);
                }
                if let Err(error) = pushed {
                    // A started attempt settles before its failure surfaces.
                    drop(stream);
                    let appended = self.append_attempt(turn, step, &mut attempt);
                    if let Err(settling) = self.settle_frames(&live, "assistant/attempt", appended)
                    {
                        return Err(settlement(format!(
                            "{error}; its durable settlement was rejected: {settling}"
                        )));
                    }
                    return Err(settlement(error));
                }
            }
            drop(stream);
            if self.cancelled() {
                // A started attempt settles before the cancellation surfaces:
                // its interrupted content, or the bare attempt.
                let content = attempt.interrupted_content();
                if content.is_empty() {
                    let appended = self.append_attempt(turn, step, &mut attempt);
                    self.settle_frames(&live, "assistant/attempt", appended)
                        .map_err(settlement)?;
                } else {
                    let message = json!({
                        "role": "assistant",
                        "content": content,
                        "source": attempt.source(
                            &provider,
                            &model,
                            attempt.assembled().ok().and_then(|(_, replay)| replay),
                        ),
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
                    let appended = attempt.records().and_then(|stream| {
                        data.insert("stream".into(), stream);
                        self.append("assistant/message", Value::Object(data), None, true)
                    });
                    self.settle_frames(&live, "assistant/message", appended)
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
                let appended = self.append_attempt(turn, step, &mut attempt);
                self.settle_frames(&live, "assistant/attempt", appended)
                    .map_err(settlement)?;
                let failure = finish["reason"]["failure"].clone();
                let input = Arc::new(RequestError {
                    agent: self.handle(),
                    turn,
                    step,
                    provider: provider.clone(),
                    failure: failure.clone(),
                    retry_policy: info.retry_policy.clone(),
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
                return Err(AttemptFailure::Provider(provider_failure(&failure)));
            }
            let (content, replay) = match attempt.assembled() {
                Ok(assembled) => assembled,
                Err(error) => {
                    let appended = self.append_attempt(turn, step, &mut attempt);
                    self.settle_frames(&live, "assistant/attempt", appended)
                        .map_err(settlement)?;
                    return Err(settlement(error));
                }
            };
            let calls = content_calls(&content);
            let message = json!({
                "role": "assistant",
                "content": content,
                "source": attempt.source(&provider, &model, replay),
                "id": super::new_id(),
            });
            let mut data = Map::new();
            data.insert("turn".into(), turn.into());
            data.insert("step".into(), step.into());
            data.insert("message".into(), message);
            if let Some(usage) = attempt.usage.clone() {
                data.insert("usage".into(), usage);
            }
            let appended = attempt.records().and_then(|stream| {
                data.insert("stream".into(), stream);
                self.append("assistant/message", Value::Object(data), None, true)
            });
            self.settle_frames(&live, "assistant/message", appended)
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
            let signal = self.tool_signal();
            let tool_step = self.tool_step.lock().unwrap().clone();
            let batch = tools
                .execute_step(&self.handle(), turn, step, &calls, &signal, tool_step)
                .await
                .map_err(settlement)?;
            // A successful `concludesTurn` result ends the turn at its step.
            return Ok(if batch.concluded {
                StepProgress::Completed
            } else {
                StepProgress::Continue
            });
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

/// One open or closed block of an attempt (`PartialBlock`).
#[derive(Default)]
struct PartialBlock {
    block_type: String,
    text: String,
    tool_call_id: Option<Value>,
    tool_call_name: Option<String>,
    tool_call_arguments: String,
    /// Set by the first `block-end`: authoritative, and freezes the block.
    block: Option<Value>,
}

/// One model attempt as streamed: its durable records and the pinned
/// `BlockAssembler` state (blocks in first-seen order, open deltas, usage,
/// finish and the provider's replay envelope).
#[derive(Default)]
struct Attempt {
    accumulator: crate::session_generation::AssistantStreamAccumulator,
    partials: std::collections::HashMap<i64, PartialBlock>,
    order: Vec<i64>,
    usage: Option<Value>,
    /// The `finish` chunk, when one arrived.
    finish: Option<Value>,
}

/// The live side of one attempt: its id and the next chunk index.
struct LiveFrames {
    attempt_id: String,
    index: u64,
}

impl Attempt {
    /// Record one chunk at `time` (the same time its live frame carries).
    fn push(&mut self, time: i64, chunk: &Value) -> Result<(), String> {
        let raw = to_raw_value(chunk).map_err(|error| error.to_string())?;
        self.accumulator.chunk(time, &raw)?;
        let index = chunk["index"].as_f64().unwrap_or_default() as i64;
        match chunk["type"].as_str().unwrap_or_default() {
            "block-start" => {
                if !self.partials.contains_key(&index) {
                    self.ensure(index, chunk["blockType"].as_str().unwrap_or_default());
                }
            }
            kind @ ("text-delta" | "reasoning-delta") => {
                let block_type = if kind == "text-delta" {
                    "text"
                } else {
                    "reasoning"
                };
                let partial = self.ensure(index, block_type);
                if partial.block.is_none() {
                    partial
                        .text
                        .push_str(chunk["text"].as_str().unwrap_or_default());
                }
            }
            "tool-call-delta" => {
                let partial = self.ensure(index, "tool-call");
                if partial.block.is_none() {
                    partial.tool_call_id = Some(chunk["id"].clone());
                    if let Some(name) = chunk["name"].as_str().filter(|name| !name.is_empty()) {
                        partial.tool_call_name = Some(name.to_owned());
                    }
                    partial
                        .tool_call_arguments
                        .push_str(chunk["argumentsDelta"].as_str().unwrap_or_default());
                }
            }
            "block-end" => {
                let block_type = chunk["block"]["type"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                let partial = self.ensure(index, &block_type);
                if partial.block.is_none() {
                    partial.block = Some(chunk["block"].clone());
                }
            }
            "usage" => self.usage = Some(chunk["usage"].clone()),
            "finish" => self.finish = Some(chunk.clone()),
            _ => {}
        }
        Ok(())
    }

    fn ensure(&mut self, index: i64, block_type: &str) -> &mut PartialBlock {
        if !self.partials.contains_key(&index) {
            self.order.push(index);
            self.partials.insert(
                index,
                PartialBlock {
                    block_type: block_type.to_owned(),
                    ..PartialBlock::default()
                },
            );
        }
        self.partials.get_mut(&index).expect("partial")
    }

    fn assemble(partial: &PartialBlock, index: i64) -> Result<Value, String> {
        if let Some(block) = &partial.block {
            return Ok(block.clone());
        }
        match partial.block_type.as_str() {
            "text" | "reasoning" => Ok(json!({"type": partial.block_type, "text": partial.text})),
            "tool-call" => Ok(json!({
                "type": "tool-call",
                "id": partial
                    .tool_call_id
                    .clone()
                    .filter(|id| !id.is_null())
                    .unwrap_or_else(|| json!(format!("call-{index}"))),
                "name": partial.tool_call_name.clone().unwrap_or_default(),
                "arguments": partial.tool_call_arguments,
            })),
            other => Err(format!(
                "cannot assemble incomplete block of type \"{other}\""
            )),
        }
    }

    /// The finish reason; `{kind:"stop"}` when the stream omitted one.
    fn finish_reason(&self) -> Value {
        self.finish
            .as_ref()
            .map(|finish| finish["reason"].clone())
            .unwrap_or_else(|| json!({"kind": "stop"}))
    }

    /// `assembled()`: completed-message blocks (a max-tokens finish drops
    /// truncated tool calls) and the provider's replay envelope, filtered in
    /// the same positions; an envelope whose block count disagrees is dropped.
    fn assembled(&self) -> Result<(Vec<Value>, Option<Value>), String> {
        let all = self
            .order
            .iter()
            .map(|index| Self::assemble(&self.partials[index], *index))
            .collect::<Result<Vec<_>, _>>()?;
        let kept: Option<Vec<bool>> = (self.finish_reason()["kind"] == "max-tokens").then(|| {
            all.iter()
                .map(|block| block["type"] != "tool-call")
                .collect()
        });
        let blocks: Vec<Value> = match &kept {
            None => all.clone(),
            Some(kept) => all
                .iter()
                .zip(kept)
                .filter(|(_, keep)| **keep)
                .map(|(block, _)| block.clone())
                .collect(),
        };
        let envelope = self
            .finish
            .as_ref()
            .and_then(|finish| finish.get("replayState"))
            .filter(|state| !state.is_null())
            .cloned();
        let Some(envelope) = envelope else {
            return Ok((blocks, None));
        };
        let Some(entries) = envelope.get("blocks").and_then(Value::as_array) else {
            return Ok((blocks, Some(envelope)));
        };
        if entries.len() != all.len() {
            return Ok((blocks, None));
        }
        let replay = match &kept {
            Some(kept) if blocks.len() != all.len() => json!({
                "response": envelope["response"],
                "blocks": entries
                    .iter()
                    .zip(kept)
                    .filter(|(_, keep)| **keep)
                    .map(|(entry, _)| entry.clone())
                    .collect::<Vec<_>>(),
            }),
            _ => envelope,
        };
        Ok((blocks, Some(replay)))
    }

    /// The attempt's stream records; read once, when the attempt settles.
    fn records(&mut self) -> Result<Value, String> {
        let accumulator = std::mem::take(&mut self.accumulator);
        serde_json::to_value(accumulator.serialize()?).map_err(|error| error.to_string())
    }

    /// `interruptedBlocks()`: the visible text and reasoning prefix,
    /// closed or open; never tool calls.
    fn interrupted_content(&self) -> Vec<Value> {
        self.order
            .iter()
            .filter_map(|index| {
                let partial = &self.partials[index];
                let kind = partial
                    .block
                    .as_ref()
                    .and_then(|block| block["type"].as_str())
                    .unwrap_or(&partial.block_type);
                if kind != "text" && kind != "reasoning" {
                    return None;
                }
                Self::assemble(partial, *index).ok()
            })
            .filter(|block| {
                matches!(block["type"].as_str(), Some("text" | "reasoning"))
                    && block["text"]
                        .as_str()
                        .is_some_and(|text| !text.trim().is_empty())
            })
            .collect()
    }

    /// The message source; `replayState` is the assembled envelope.
    fn source(&self, provider: &str, model: &str, replay: Option<Value>) -> Value {
        let mut source = json!({"kind": "model", "provider": provider, "model": model});
        if let Some(replay) = replay {
            source["replayState"] = replay;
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
        crate::debug_assert_host_thread!();
        self.refuse_reentry()?;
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
        crate::debug_assert_host_thread!();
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
        crate::debug_assert_host_thread!();
        self.send(message, InboxTarget::NextStep, false)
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
        let activity = self.running.lock().unwrap();
        if activity.running && !activity.settling && !activity.maintenance {
            AgentStatusKind::Running
        } else {
            AgentStatusKind::Idle
        }
    }
    fn run_maintenance(
        &self,
        job: crate::plugin_host::registries::MaintenanceJob,
    ) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let agent = self.me.upgrade().expect("live agent");
        Box::pin(async move { Agent::run_maintenance(&agent, job).await })
    }
    fn append_if_seq(
        &self,
        expected: u64,
        kind: &str,
        data: Value,
        source_event_seqs: Option<Vec<u64>>,
        surface_append: bool,
    ) -> Result<Option<u64>, String> {
        Agent::append_if_seq(
            self,
            expected,
            kind,
            data,
            source_event_seqs,
            surface_append,
        )
    }
    fn followup(&self, message: Value) -> Result<(), String> {
        Agent::followup(self, message)
    }
    fn steer(&self, message: Value) -> Result<(), String> {
        Agent::steer(self, message)
    }
    fn cancel(&self, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        Agent::cancel(self, cause, keep_inbox)
    }
    fn when_idle(&self) -> crate::plugin_host::BoxFuture<'static, ()> {
        let agent = self.me.upgrade().expect("live agent");
        Box::pin(async move { Agent::when_idle(&agent).await })
    }
    fn seq(&self) -> u64 {
        Agent::seq(self)
    }
    fn options(&self) -> AgentOptions {
        self.options.lock().unwrap().clone()
    }
    fn model_current(&self) -> Option<ModelSelection> {
        self.current_selection()
    }
    fn model_select(&self, selection: &ModelSelection) -> Result<(), String> {
        self.select_model(selection)
    }
    fn flush(&self) -> crate::plugin_host::BoxFuture<'static, Result<bool, String>> {
        let session = self.session.clone();
        Box::pin(async move { session.flush(None).await.map(|()| true) })
    }
    fn start_source(&self) -> SessionStartSource {
        *self.source.lock().unwrap()
    }
    fn inherited_event_count(&self) -> u64 {
        self.sync();
        self.observed.lock().unwrap().inherited
    }
    fn cancel_cause(&self) -> Option<CancelCause> {
        Agent::cancel_cause(self)
    }
    fn activity_signal(
        &self,
        signal: &crate::plugin_host::registries::Signal,
    ) -> Option<crate::plugins::shell::signal::AbortSignal> {
        // Each activity has its own channel: only the current one's
        // receivers follow its controller.
        let current = signal.same_channel(&self.activity.lock().unwrap().subscribe());
        current.then(|| self.caller_abort.lock().unwrap().signal())
    }
    fn request_context(&self) -> Option<Value> {
        let raw = self.session.request_context().ok().flatten()?;
        serde_json::from_str(raw.get()).ok()
    }
}

/// A notification read from the log, delivered by [`Agent::pump`].
enum Notice {
    Event(Arc<Value>),
    Inserted(Value),
    Claimed(Value, u64),
    Discarded(Value),
}

/// The observers selected for the notices of one read.
struct Snapshot {
    /// The invocation of whoever read (appended) these rows: observers run
    /// under it, not under the delivering task's (ask 30).
    invocation: Option<crate::plugin_host::Invocation>,
    event: Vec<Arc<<SessionEvent as Event>::Listener>>,
    inserted: Vec<Arc<<AgentInboxInserted as Event>::Listener>>,
    claimed: Vec<Arc<<AgentInboxClaimed as Event>::Listener>>,
    discarded: Vec<Arc<<AgentInboxDiscarded as Event>::Listener>>,
}

/// The agent's view of its committed log: every event by seq, the pending
/// lists replayed from `agent/inbox/spliced`, and undelivered notices.
#[derive(Default)]
struct Observed {
    /// `modelSelection` projection: the selection of the latest request.
    model_last_used: Option<ModelSelection>,
    /// A recorded selection not yet used by a matching request.
    model_pending: Option<ModelSelection>,
    /// Logical rows read, the header included.
    rows: usize,
    events: Vec<Arc<Value>>,
    next_step: Vec<Value>,
    next_turn: Vec<Value>,
    open_turn: u64,
    /// Notices of the rows being folded.
    pending: VecDeque<Notice>,
    /// `agent/inbox/claimed` notices of a claim whose splices are still
    /// being read: both splices publish before either claim notice.
    held: Vec<Notice>,
    /// Notices awaiting delivery, with their observers.
    queue: VecDeque<(Notice, Arc<Snapshot>)>,
    /// A delivery loop is running.
    delivering: bool,
    /// The thread running `session/event` observers, while they run.
    publishing: Option<std::thread::ThreadId>,
    /// The fork-inherited prefix length: the seq of the last inherited
    /// `session/end-seed` marker.
    inherited: u64,
}

impl Observed {
    /// The `modelSelection` fold (pinned model-selection.ts:72): a recorded
    /// selection becomes pending; a request header records the selection
    /// it used and retires a matching pending one.
    fn fold_model(&mut self, event: &Value) {
        match event["type"].as_str() {
            Some("model/selection") => {
                if let Ok(selection) =
                    serde_json::from_value::<ModelSelection>(event["data"].clone())
                {
                    if self.model_pending.as_ref() != Some(&selection) {
                        self.model_pending = Some(selection);
                    }
                }
            }
            Some("request/header") => {
                let header = &event["data"]["header"];
                let config = &header["config"];
                let (Some(provider), Some(model)) =
                    (config["provider"].as_str(), config["model"].as_str())
                else {
                    return;
                };
                let effort = if header["adapterDefaults"]["reasoningEffort"] == true {
                    None
                } else {
                    config["reasoningEffort"].as_str().map(str::to_owned)
                };
                let used = ModelSelection {
                    provider: provider.to_owned(),
                    model: model.to_owned(),
                    reasoning_effort: effort,
                };
                if self.model_pending.as_ref() == Some(&used) {
                    self.model_pending = None;
                }
                self.model_last_used = Some(used);
            }
            _ => {}
        }
    }

    /// Advance the inbox mirror by one event and queue its notices
    /// (packages/core/agent-loop/src/inbox.ts `mutate` and `claim`).
    fn fold(&mut self, event: &Arc<Value>) {
        let data = &event["data"];
        let claim = event["type"] == "agent/inbox/spliced"
            && data["outcome"] != "canceled"
            && data["inserted"].as_array().is_none_or(Vec::is_empty)
            && js_index(&data["removedCount"]) > 0;
        let completes_claim = claim && data["target"] != "next-step";
        if !completes_claim {
            self.release_claims();
        }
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
                let inserted: Vec<Value> = data["inserted"].as_array().cloned().unwrap_or_default();
                let removed: Vec<Value> = queue
                    .splice(start..start + count, inserted.clone())
                    .collect();
                if data["outcome"] == "canceled" {
                    self.pending
                        .extend(removed.into_iter().map(Notice::Discarded));
                } else {
                    let turn = self.open_turn;
                    let notices = removed
                        .into_iter()
                        .map(|message| Notice::Claimed(message, turn));
                    if claim {
                        self.held.extend(notices);
                    } else {
                        self.pending.extend(notices);
                    }
                }
                self.pending
                    .extend(inserted.into_iter().map(Notice::Inserted));
            }
            _ => {}
        }
        if completes_claim {
            self.release_claims();
        }
    }

    /// Queue the held claim notices after their splices.
    fn release_claims(&mut self) {
        let held = std::mem::take(&mut self.held);
        self.pending.extend(held);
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
    me: Weak<Agents>,
    ctx: Context,
    persistence: Arc<SessionPersistence>,
    agents: Mutex<Vec<Arc<Agent>>>,
    /// The installed loop configuration (`dsh-agent-loop`), when installed.
    factory: Mutex<Option<Value>>,
    /// Admitted create/resume calls still running (`ownership.track`):
    /// unloading the loop waits for them.
    inflight: watch::Sender<usize>,
    /// Held while a loop is installed: Session persistence closes its
    /// writers only after the loop's teardowns finished.
    hold: Mutex<Option<super::session_persistence_jsonl::PersistenceHold>>,
}

/// One admitted create/resume; dropping it releases the admission.
struct Admission<'a>(&'a Agents);
impl Drop for Admission<'_> {
    fn drop(&mut self) {
        self.0.inflight.send_modify(|count| *count -= 1);
    }
}

impl Agents {
    pub fn get(&self, id: &str) -> Option<Arc<Agent>> {
        crate::debug_assert_host_thread!();
        self.agents
            .lock()
            .unwrap()
            .iter()
            .find(|agent| agent.id == id && agent.listed.load(std::sync::atomic::Ordering::SeqCst))
            .cloned()
    }

    /// `agents.turnBoundaryOf(session)` (ask 22) for the live agent `id`:
    /// the turn and step positions of its committed events.
    pub fn turn_boundary_of(
        &self,
        id: &str,
    ) -> Option<crate::plugin_host::registries::agents::TurnBoundary> {
        let agent = self.get(id)?;
        let mut boundary = crate::plugin_host::registries::agents::TurnBoundary::default();
        for event in AgentHandle::snapshot_events(&*agent, 0, None) {
            boundary.apply(&event);
        }
        Some(boundary)
    }

    /// The agent-scoped context of the live agent `id` (ask 54): what its
    /// own plugins register through, so a plugin can register agent-only
    /// tools for agents it did not create.
    pub fn context_of(&self, id: &str) -> Option<Context> {
        self.get(id).map(|agent| agent.scope.clone())
    }

    /// Exactly the agent behind `handle` while it is registered, listed or
    /// still inside its creation `setup` (`setup(agentCtx, agent)` receives
    /// a usable agent: its inbox is readable before it is listed).
    pub fn registered(&self, handle: &AgentRef) -> Option<Arc<Agent>> {
        self.agents
            .lock()
            .unwrap()
            .iter()
            .find(|agent| std::ptr::addr_eq(Arc::as_ptr(agent), Arc::as_ptr(handle)))
            .cloned()
    }

    /// Any registered agent under `id`, listed or still being set up.
    fn claimed(&self, id: &str) -> bool {
        self.agents
            .lock()
            .unwrap()
            .iter()
            .any(|agent| agent.id == id)
    }

    /// The live agents in registration order.
    pub fn list(&self) -> Vec<AgentRef> {
        crate::debug_assert_host_thread!();
        self.agents
            .lock()
            .unwrap()
            .iter()
            .filter(|agent| agent.listed.load(std::sync::atomic::Ordering::SeqCst))
            .map(|agent| agent.clone() as AgentRef)
            .collect()
    }

    /// Admit one create/resume while the loop is installed.
    fn admit(&self) -> Result<Admission<'_>, String> {
        let factory = self.factory.lock().unwrap();
        if factory.is_none() {
            return Err("no agent factory registered (load an agent-loop plugin)".into());
        }
        self.inflight.send_modify(|count| *count += 1);
        drop(factory);
        Ok(Admission(self))
    }

    fn me(&self) -> Arc<Agents> {
        self.me.upgrade().expect("live agents service")
    }

    /// Fail an admitted create/resume once its agent is being disposed or
    /// the loop was unloaded (`assertLive`).
    fn assert_live(&self, agent: &Agent) -> Result<(), String> {
        if agent.disposing() {
            return Err(format!("agent \"{}\" lifecycle disposed", agent.id));
        }
        if self.factory.lock().unwrap().is_none() {
            return Err("agent loop is not active".into());
        }
        Ok(())
    }

    fn adopt(
        &self,
        owner: &Context,
        header: &Header,
        session: Arc<BufferedSessionEvents>,
        options: AgentOptions,
        source: SessionStartSource,
    ) -> Result<Arc<Agent>, String> {
        crate::debug_assert_host_thread!();
        let mut header_json = serde_json::to_value(header).unwrap_or(Value::Null);
        if let Value::Object(map) = &mut header_json {
            let mut ordered = Map::new();
            ordered.insert("type".into(), "session".into());
            ordered.extend(std::mem::take(map));
            *map = ordered;
        }
        let id = String::from_utf16_lossy(&header.id.0);
        // The agent's scope is a child of its owner: it ends with the owner.
        let fiber = owner.owned_plugin(
            Arc::new(AgentScope),
            Value::Null,
            Scope {
                receiver: Some(id.clone()),
                ..Scope::default()
            },
        )?;
        let scope = owner.for_fiber(fiber);
        let request = session.request_state().unwrap_or_default();
        let agent = Arc::new_cyclic(|me| Agent {
            me: me.clone(),
            owner: self.me.clone(),
            ctx: self.ctx.clone(),
            scope,
            id,
            header: header_json,
            source: Mutex::new(source),
            session,
            observed: Mutex::default(),
            options: Mutex::new(options),
            listed: Default::default(),
            request: Mutex::new(request),
            header_logged: std::sync::atomic::AtomicBool::new(false),
            starts_series: std::sync::atomic::AtomicBool::new(false),
            projection: Mutex::default(),
            tool_step: Mutex::default(),
            running: Mutex::new(Activity::default()),
            idle: watch::channel(true).0,
            shutdown: watch::channel(false).0,
            caller: watch::channel(false).0,
            caller_abort: Mutex::default(),
            activity: Mutex::new(watch::channel(false).0),
            retired: Mutex::default(),
            cancel_reason: CancelReason::default(),
            teardown: Mutex::default(),
            publication: watch::channel(false).0,
            ready: Default::default(),
            drained: Default::default(),
            attempts: Default::default(),
            stream_revision: Default::default(),
        });
        // The stored log is history: only rows committed after adoption
        // are notified.
        agent.sync_silently();
        self.agents.lock().unwrap().push(agent.clone());
        Ok(agent)
    }

    /// Publish an adopted agent (`initializeAgent`): restore an interrupted
    /// claim (resume), then run `agent/created` serially with the Session
    /// retained; check liveness after the listeners settle. A failure or a
    /// listener panic cancels without releasing queued input and tears the
    /// agent down (one `agent/disposed`).
    async fn publish(
        &self,
        agent: &Arc<Agent>,
        restore_claims: bool,
        setup: Option<AgentSetup>,
    ) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        /// Clears `publication` however publication ends; a publication
        /// abandoned midway (its create/resume future dropped) also tears
        /// the registered agent down, as no caller will own it.
        struct Publishing {
            agent: Arc<Agent>,
            service: Arc<Agents>,
            done: bool,
        }
        impl Drop for Publishing {
            fn drop(&mut self) {
                self.agent.publication.send_replace(false);
                if !self.done {
                    let _ = self.agent.cancel(CancelCause::Disposed, true);
                    let (agent, service) = (self.agent.clone(), self.service.clone());
                    if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                        let invocation = crate::plugin_host::Invocation::current();
                        runtime.spawn(async move {
                            let teardown = async move {
                                let _ = agent.teardown(service).await;
                            };
                            match invocation {
                                Some(id) => id.scope(teardown).await,
                                None => teardown.await,
                            }
                        });
                    }
                }
            }
        }
        agent.publication.send_replace(true);
        let mut publishing = Publishing {
            agent: agent.clone(),
            service: self.me(),
            done: false,
        };
        // Publication runs as maintenance (pinned index.ts:621): a wake from
        // an `agent/created` listener stays latched until it settles, and a
        // failed creation keeps that input queued instead of running it.
        let result = agent
            .run_maintenance(|_signal| async {
                let result = async {
                    self.assert_live(agent)?;
                    if restore_claims {
                        agent.session.restore_interrupted_claims()?;
                        agent.pump();
                    }
                    // `setup(agent.ctx, agent)`: agent-scoped registrations,
                    // before the agent is listed and announced.
                    if let Some(setup) = setup {
                        let called = catch_unwind(AssertUnwindSafe(|| {
                            setup(agent.scope.clone(), agent.handle())
                        }))
                        .map_err(|_| "agent setup panicked".to_owned())?;
                        CatchUnwind(called)
                            .await
                            .map_err(|()| "agent setup panicked".to_owned())??;
                        self.assert_live(agent)?;
                    }
                    agent
                        .listed
                        .store(true, std::sync::atomic::Ordering::SeqCst);
                    for listener in self.ctx.listeners_for::<AgentCreated>(&agent.id) {
                        self.assert_live(agent)?;
                        let called = catch_unwind(AssertUnwindSafe(|| listener(agent.handle())))
                            .map_err(|_| format!("{} listener panicked", AgentCreated::NAME))?;
                        CatchUnwind(called)
                            .await
                            .map_err(|()| format!("{} listener panicked", AgentCreated::NAME))??;
                    }
                    self.assert_live(agent)
                }
                .await;
                if result.is_err() {
                    // Before the maintenance phase ends: no latched wake runs.
                    let _ = agent.cancel(CancelCause::Disposed, true);
                }
                result
            })
            .await;
        if result.is_ok() {
            agent.ready.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        publishing.done = true;
        drop(publishing);
        if let Err(error) = result {
            if let Err(disposal) = agent.teardown(self.me()).await {
                self.ctx.warn(format!("agent {}: {disposal}", agent.id));
            }
            return Err(error);
        }
        Ok(())
    }

    /// Create an agent over a new Session (`agents.create`); events its
    /// `agent/created` listeners append are notified like any other.
    pub async fn create(
        &self,
        id: &str,
        cwd: &str,
        provider: &str,
        model: &str,
    ) -> Result<Arc<Agent>, String> {
        let options = CreateAgentOptions {
            session_id: id.to_owned(),
            meta: AgentMeta {
                cwd: Some(cwd.to_owned()),
                ..AgentMeta::default()
            },
            agent_options: AgentOptions {
                provider: Some(provider.to_owned()),
                model: Some(model.to_owned()),
                ..AgentOptions::default()
            },
            ..CreateAgentOptions::default()
        };
        self.create_owned(None, options).await
    }

    /// `agents.create(ownerCtx, options)`: an agent over a new Session whose
    /// lifecycle `owner` owns (it is disposed when `owner` ends), with
    /// header `meta`, an optional seed, loop options and `setup`.
    pub async fn create_with(
        &self,
        owner: &Context,
        options: CreateAgentOptions,
    ) -> Result<Arc<Agent>, String> {
        self.create_owned(Some(owner), options).await
    }

    async fn create_owned(
        &self,
        owner: Option<&Context>,
        options: CreateAgentOptions,
    ) -> Result<Arc<Agent>, String> {
        crate::debug_assert_host_thread!();
        crate::debug_assert_host_thread!();
        let _admission = self.admit()?;
        let id = options.session_id.clone();
        if self.claimed(&id) {
            return Err(format!("agent for session \"{id}\" already exists"));
        }
        let aborted =
            |signal: &Option<Signal>| signal.as_ref().is_some_and(|signal| *signal.borrow());
        if aborted(&options.signal) {
            return Err(format!("agent \"{id}\" creation aborted"));
        }
        let meta = &options.meta;
        let header = Header {
            version: crate::session_files::CURRENT,
            stored_version: crate::session_files::CURRENT,
            id: id.as_str().into(),
            created_at: super::now_ms() as u64,
            cwd: meta.cwd.as_deref().map(Into::into),
            parent: meta.parent_session.as_deref().map(Into::into),
            seeded: meta.is_seeded,
            origin: meta.origin.clone(),
            delegation_depth: meta.delegation_depth,
            agent_preset: meta.agent_preset.as_deref().map(Into::into),
        };
        // The constructor log: the seed, then its marker (pinned session
        // index.ts:424): a seeded child owns one tagged marker at its
        // inherited cut; any other seed ends with a plain one.
        let mut log: Vec<String> = Vec::new();
        if let Some(seed) = &options.seed {
            for event in seed {
                log.push(serde_json::to_string(event).map_err(|error| error.to_string())?);
            }
            let inherited =
                meta.is_seeded && options.inherited_event_count == Some(seed.len() as u64);
            let last_is_marker = seed
                .last()
                .is_some_and(|event| event["type"] == "session/end-seed");
            if inherited || !last_is_marker {
                let data = if inherited {
                    json!({"inherited": true})
                } else {
                    json!({})
                };
                log.push(
                    json!({"type": "session/end-seed", "data": data, "seq": seed.len(), "time": super::now_ms()})
                        .to_string(),
                );
            }
        }
        // A forked child stores its constructor log against the parent
        // (`parentSource`); any other seed is appended after creation.
        let (session, unstored) = match &options.parent_source {
            Some((parent, end_seq)) if options.seed.is_some() => {
                let parent: crate::wire::WireText = parent.as_str().into();
                let session = self.persistence.fork_inherited(
                    &header,
                    options.inherited_event_count,
                    crate::sqlite_sessions::ForkSource {
                        session_id: &parent,
                        end_seq: *end_seq,
                        events: &log,
                    },
                )?;
                (session, Vec::new())
            }
            _ => (
                self.persistence
                    .create_inherited(&header, options.inherited_event_count)?,
                log,
            ),
        };
        let stored = if unstored.is_empty() {
            Ok(())
        } else {
            session.publish(unstored)
        };
        let owner_ctx = owner.cloned().unwrap_or_else(|| self.ctx.clone());
        let agent = match stored.and_then(|()| {
            self.adopt(
                &owner_ctx,
                &header,
                session.clone(),
                options.agent_options,
                SessionStartSource::Startup,
            )
        }) {
            Ok(agent) => agent,
            Err(error) => {
                self.persistence.dispose(&session).await?;
                return Err(error);
            }
        };
        if aborted(&options.signal) {
            let _ = agent.teardown(self.me()).await;
            return Err(format!("agent \"{id}\" creation aborted"));
        }
        // `session/created`: the new Session exists, before `setup` appends.
        let created: AgentRef = agent.clone();
        for listener in self.ctx.listeners_for::<crate::plugin_host::registries::agents::SessionCreated>(&agent.id) {
            contained(&self.ctx, crate::plugin_host::registries::agents::SessionCreated::NAME, || listener(&created));
        }
        self.publish(&agent, false, options.setup).await?;
        if let Some(owner) = owner {
            self.own(owner, &agent)?;
        }
        Ok(agent)
    }

    /// The owner's disposal disposes the agent it owns.
    fn own(&self, owner: &Context, agent: &Arc<Agent>) -> Result<(), String> {
        let (service, agent) = (self.me(), Arc::downgrade(agent));
        owner
            .effect_async(move || {
                Box::pin(async move {
                    if let Some(agent) = agent.upgrade() {
                        let _ = service.dispose_agent(&agent).await;
                    }
                })
            })
            .map(drop)
    }

    /// Restore a stored Session (`agents.resume`): an interrupted turn is
    /// closed durably before the agent exists; its interrupted claim
    /// returns to the queue (observably) before `agent/created` runs with
    /// source `resume`.
    pub async fn resume(
        &self,
        id: &str,
        provider: &str,
        model: &str,
    ) -> Result<Arc<Agent>, String> {
        let options = ResumeAgentOptions {
            session_id: id.to_owned(),
            agent_options: AgentOptions {
                provider: Some(provider.to_owned()),
                model: Some(model.to_owned()),
                ..AgentOptions::default()
            },
            ..ResumeAgentOptions::default()
        };
        self.resume_owned(None, options).await
    }

    /// `agents.resume(ownerCtx, options)` with loop options and `setup`.
    pub async fn resume_with(
        &self,
        owner: &Context,
        options: ResumeAgentOptions,
    ) -> Result<Arc<Agent>, String> {
        self.resume_owned(Some(owner), options).await
    }

    pub(crate) async fn resume_owned(
        &self,
        owner: Option<&Context>,
        options: ResumeAgentOptions,
    ) -> Result<Arc<Agent>, String> {
        let _admission = self.admit()?;
        let id = options.session_id.clone();
        if self.claimed(&id) {
            return Err(format!("SDK session is already open or opening: {id}"));
        }
        if options
            .signal
            .as_ref()
            .is_some_and(|signal| *signal.borrow())
        {
            return Err(format!("agent \"{id}\" creation aborted"));
        }
        let header = self
            .persistence
            .store
            .header_for_id(&id.as_str().into())?
            .ok_or_else(|| format!("session \"{id}\" was not found"))?;
        let session = self.persistence.open(&id)?;
        let repaired = match session
            .close_interrupted_turn()
            .and_then(|()| session.end_restored_seed())
        {
            Ok(()) => session.flush(None).await,
            Err(error) => Err(error),
        };
        if let Err(error) = repaired {
            self.persistence.dispose(&session).await?;
            return Err(error);
        }
        let owner_ctx = owner.cloned().unwrap_or_else(|| self.ctx.clone());
        let agent = match self.adopt(
            &owner_ctx,
            &header,
            session.clone(),
            options.agent_options,
            SessionStartSource::Resume,
        ) {
            Ok(agent) => agent,
            Err(error) => {
                self.persistence.dispose(&session).await?;
                return Err(error);
            }
        };
        self.publish(&agent, true, options.setup).await?;
        if let Some(owner) = owner {
            self.own(owner, &agent)?;
        }
        Ok(agent)
    }

    /// Dispose the agent registered under `id` now (`agents.dispose`).
    pub async fn dispose(&self, id: &str) -> Result<(), String> {
        let agent = self.get(id).ok_or_else(|| format!("unknown agent {id}"))?;
        agent.teardown(self.me()).await
    }

    /// Dispose exactly this agent; every owner awaits the same teardown,
    /// and a replacement registered under the same id is left alone.
    pub async fn dispose_agent(&self, agent: &Arc<Agent>) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        if !Weak::ptr_eq(&agent.owner, &self.me) {
            return Err(format!(
                "agent \"{}\" belongs to another agents service",
                agent.id
            ));
        }
        agent.teardown(self.me()).await
    }

    /// Dispose every agent: abort owned work, wait for each loop, close writers.
    pub async fn dispose_all(&self) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        let started = self.start_teardowns();
        let mut errors = Vec::new();
        for teardown in started {
            if let Err(error) = teardown
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            {
                errors.push(error);
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }

    /// Start every live agent's teardown at once (none waits for another
    /// to finish first), returning the joins.
    fn start_teardowns(&self) -> Vec<tokio::task::JoinHandle<Result<(), String>>> {
        let agents: Vec<Arc<Agent>> = self.agents.lock().unwrap().clone();
        agents
            .into_iter()
            .map(|agent| {
                let service = self.me();
                crate::plugin_host::Invocation::spawn(async move { agent.teardown(service).await })
            })
            .collect()
    }

    /// Unload the loop: refuse new admissions, let admitted calls finish
    /// (their liveness checks fail them), then dispose every agent.
    async fn unload(&self) -> Result<(), String> {
        *self.factory.lock().unwrap() = None;
        // As the pinned factory: start every tracked teardown, then join
        // them together with the admitted startup work (whose liveness
        // checks fail it), so no teardown waits behind another.
        let started = self.start_teardowns();
        let mut inflight = self.inflight.subscribe();
        let _ = inflight.wait_for(|count| *count == 0).await;
        let mut errors = Vec::new();
        for teardown in started {
            if let Err(error) = teardown
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            {
                errors.push(error);
            }
        }
        if let Err(error) = self.dispose_all().await {
            errors.push(error);
        }
        // Every teardown finished: the writers may close now.
        self.hold.lock().unwrap().take();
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
        let agents = Arc::new_cyclic(|me| Agents {
            me: me.clone(),
            ctx: ctx.clone(),
            persistence,
            agents: Mutex::default(),
            factory: Mutex::default(),
            inflight: watch::channel(0).0,
            hold: Mutex::default(),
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
        *agents.hold.lock().unwrap() = Some(agents.persistence.hold());
        let owner = ctx.clone();
        ctx.effect_async(move || {
            Box::pin(async move {
                if let Err(error) = agents.unload().await {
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
        session
            .append_inbox(InboxTarget::NextTurn, message("a"))
            .unwrap();
        session
            .append_inbox(InboxTarget::NextTurn, message("b"))
            .unwrap();
        session
            .append_inbox(InboxTarget::NextStep, message("c"))
            .unwrap();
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
        observed.release_claims();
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

    /// Lifecycle interleavings from the spine2 review, on a real host.
    /// Codex spine2/3 item 9: settlement assembles open deltas, drops tool
    /// calls truncated by max-tokens, and filters the provider's replay
    /// entries in the same positions (pinned assembler.ts).
    #[test]
    fn attempt_assembles_like_the_pinned_block_assembler() {
        let mut attempt = Attempt::default();
        for chunk in [
            json!({"type": "block-start", "index": 0, "blockType": "reasoning"}),
            json!({"type": "reasoning-delta", "index": 0, "text": "think"}),
            json!({"type": "block-start", "index": 1, "blockType": "text"}),
            json!({"type": "text-delta", "index": 1, "text": "open"}),
            json!({"type": "tool-call-delta", "index": 2, "id": "c1", "name": "bash", "argumentsDelta": "{\"cmd"}),
            json!({"type": "finish", "reason": {"kind": "max-tokens"},
                "replayState": {"response": "r", "blocks": [{"sig": 0}, {"sig": 1}, {"sig": 2}]}}),
        ] {
            attempt.push(1, &chunk).unwrap();
        }
        let (blocks, replay) = attempt.assembled().unwrap();
        assert_eq!(
            blocks,
            vec![
                json!({"type": "reasoning", "text": "think"}),
                json!({"type": "text", "text": "open"}),
            ]
        );
        assert_eq!(
            replay,
            Some(json!({"response": "r", "blocks": [{"sig": 0}, {"sig": 1}]}))
        );
        // A count mismatch drops the envelope.
        let mut short = Attempt::default();
        short
            .push(1, &json!({"type": "text-delta", "index": 0, "text": "x"}))
            .unwrap();
        short
            .push(
                1,
                &json!({"type": "finish", "reason": {"kind": "stop"},
                "replayState": {"response": "r", "blocks": []}}),
            )
            .unwrap();
        assert_eq!(short.assembled().unwrap().1, None);
    }

    mod lifecycle {
        use super::*;
        use crate::plugin_host::registries::agents::PreStepDecision;
        use crate::plugin_host::{FiberState, Root, RootFacts};
        use std::collections::HashMap;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        use std::time::Duration;

        struct Host {
            ctx: Context,
            _dir: tempfile::TempDir,
        }

        fn package(name: &str) -> Arc<dyn Plugin> {
            crate::plugins::core::plugin(name)
                .or_else(|| super::super::plugin(name))
                .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
                .unwrap_or_else(|| panic!("no plugin {name}"))
        }

        fn host() -> Host {
            let dir = tempfile::tempdir().unwrap();
            let ctx = Root::new(RootFacts {
                home: dir.path().to_path_buf(),
                cwd: dir.path().to_string_lossy().into_owned(),
                env: HashMap::new(),
                platform: "darwin",
                resolve_package: Box::new(|_| None),
            });
            let root = dir.path().join("sessions").to_string_lossy().into_owned();
            for (name, config) in [
                (
                    "@deepseek-ai/dsh-session-persistence-jsonl",
                    json!({"root": root, "compression": "none"}),
                ),
                ("@deepseek-ai/dsh-llm", json!({})),
                ("@deepseek-ai/dsh-agent", json!({})),
                ("@deepseek-ai/dsh-agent-loop", json!({})),
            ] {
                let fiber = ctx.plugin(package(name), config, Scope::default()).unwrap();
                assert_eq!(
                    fiber.state(),
                    FiberState::Active,
                    "{name}: {:?}",
                    fiber.error()
                );
            }
            Host { ctx, _dir: dir }
        }

        impl Host {
            fn agents(&self) -> Arc<Agents> {
                self.ctx.get::<Agents>("agents").unwrap()
            }
            async fn create(&self, id: &str) -> Result<Arc<Agent>, String> {
                let cwd = self._dir.path().to_string_lossy().into_owned();
                self.agents().create(id, &cwd, "mock", "mock").await
            }
            fn count_disposed(&self) -> Arc<AtomicUsize> {
                let count = Arc::new(AtomicUsize::new(0));
                let seen = count.clone();
                self.ctx
                    .on::<AgentDisposed>(Arc::new(move |_: &AgentRef| {
                        seen.fetch_add(1, Ordering::SeqCst);
                    }))
                    .unwrap();
                count
            }
        }

        fn reminder(text: &str) -> Value {
            let message = InboxMessage::schedule_reminder(&WireText::from(text)).unwrap();
            serde_json::from_str(message.json().get()).unwrap()
        }

        /// The `llm/stream` error channel: a middleware's thrown chunk
        /// settles the started attempt and fails the turn with its message,
        /// without a provider finish.
        #[tokio::test]
        async fn a_thrown_stream_fails_the_turn_after_settling_the_attempt() {
            use crate::plugin_host::registries::llm::{thrown_chunk, Chunks, LlmStream, StreamNext};
            let host = host();
            host.ctx
                .on::<LlmStream>(Arc::new(|_options: Arc<GenerateOptions>, _next: StreamNext| {
                    Box::new(Chunks(vec![thrown_chunk("disk unavailable")].into()))
                        as crate::plugin_host::registries::llm::BoxStream
                }))
                .unwrap();
            let errors = Arc::new(Mutex::new(Vec::<String>::new()));
            let seen = errors.clone();
            host.ctx
                .on::<AgentError>(Arc::new(move |_: &AgentRef, _: u64, _: u64, error: &str| {
                    seen.lock().unwrap().push(error.to_owned());
                }))
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("x1", &cwd, "unregistered", "m").await.unwrap();
            agent.followup(reminder("go")).unwrap();
            agent.when_idle().await;
            let errors = errors.lock().unwrap().clone();
            assert_eq!(errors.len(), 1, "{errors:?}");
            assert!(errors[0].contains("disk unavailable"), "{errors:?}");
            let types: Vec<String> = agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap()["type"].as_str().unwrap().to_owned())
                .collect();
            assert!(types.iter().any(|kind| kind == "assistant/attempt"), "{types:?}");
            assert!(!types.iter().any(|kind| kind == "assistant/message"), "{types:?}");
        }

        /// request-reconstruction.spec.ts: a `request/header` series marker
        /// follows only an entered step whose decision starts a request
        /// series (`startsRequestSeries`); with a changed header the change
        /// keeps `startsSeries`; a listener that rebuilds `Enter` keeps it.
        async fn series_reasons(change_header: bool, rebuilders: bool) -> Vec<(Value, Value)> {
            struct Capture;
            impl crate::plugin_host::registries::llm::Adapter for Capture {
                fn model_info(&self, _: &str, _: &str) -> Result<crate::plugin_host::registries::llm::ModelInfo, String> {
                    Ok(crate::plugin_host::registries::llm::ModelInfo::default())
                }
                fn stream(&self, _options: GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
                    Box::new(crate::plugin_host::registries::llm::Chunks(
                        vec![json!({"type": "finish", "reason": {"kind": "stop"}})].into(),
                    ))
                }
            }
            let host = host();
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let _adapter = llm.register_adapter(&host.ctx, vec!["cap".into()], Arc::new(Capture)).unwrap();
            // A context-appending wrapper that rebuilds the decision from
            // its messages, on either side of the series listener.
            let rebuild = |label: &'static str| -> Arc<dyn Fn(Arc<PreStep>, PreStepNext) -> crate::plugin_host::BoxFuture<'static, Result<PreStepDecision, String>> + Send + Sync> {
                Arc::new(move |_input: Arc<PreStep>, next: PreStepNext| {
                    Box::pin(async move {
                        match next().await? {
                            PreStepDecision::Enter { mut messages } => {
                                messages.push(reminder(label));
                                Ok(PreStepDecision::Enter { messages })
                            }
                            PreStepDecision::Reject => Ok(PreStepDecision::Reject),
                        }
                    })
                })
            };
            if rebuilders {
                host.ctx.on::<AgentPreStep>(rebuild("outer context")).unwrap();
            }
            host.ctx
                .on::<AgentPreStep>(Arc::new(|input: Arc<PreStep>, next: PreStepNext| {
                    Box::pin(async move {
                        let decision = next().await?;
                        if input.turn == 2 && matches!(decision, PreStepDecision::Enter { .. }) {
                            input.starts_request_series.store(true, Ordering::SeqCst);
                        }
                        Ok(decision)
                    })
                }))
                .unwrap();
            if rebuilders {
                host.ctx.on::<AgentPreStep>(rebuild("inner context")).unwrap();
            }
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("s1", &cwd, "cap", "m").await.unwrap();
            agent.followup(reminder("first")).unwrap();
            agent.when_idle().await;
            if change_header {
                agent
                    .select_model(&crate::plugin_host::registries::agents::ModelSelection {
                        provider: "cap".into(),
                        model: "m2".into(),
                        reasoning_effort: None,
                    })
                    .unwrap();
            }
            agent.followup(reminder("second series")).unwrap();
            agent.when_idle().await;
            agent.followup(reminder("third")).unwrap();
            agent.when_idle().await;
            agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap())
                .filter(|event| event["type"] == "request/header")
                .map(|event| (event["data"]["reason"].clone(), event["data"]["startsSeries"].clone()))
                .collect()
        }

        #[tokio::test]
        async fn starts_a_new_request_series_only_when_the_admitted_step_asks_for_one() {
            assert_eq!(series_reasons(false, false).await, [(json!("initial"), Value::Null), (json!("series"), Value::Null)]);
        }

        #[tokio::test]
        async fn retains_the_explicit_series_boundary_when_that_request_also_changes_its_header() {
            assert_eq!(series_reasons(true, false).await, [(json!("initial"), Value::Null), (json!("change"), json!(true))]);
        }

        #[tokio::test]
        async fn keeps_the_series_declaration_when_a_listener_rebuilds_the_enter_decision() {
            assert_eq!(series_reasons(false, true).await, [(json!("initial"), Value::Null), (json!("series"), Value::Null)]);
        }

        /// Ask A6: the step resolves its call config (`prepareCall`): the
        /// selected effort, else the model's default effort and maxTokens,
        /// reach `GenerateOptions.body` and the request header marks the
        /// adapter-filled ones; an unsupported effort fails the step unsent.
        #[tokio::test]
        async fn resolved_call_config_reaches_the_request_body() {
            use crate::plugin_host::registries::agents::{AgentMeta, AgentOptions, CreateAgentOptions, ModelSelection};
            use crate::plugin_host::registries::llm::{ModelInfo, ReasoningInfo};
            struct Capture(Arc<Mutex<Vec<Value>>>);
            impl crate::plugin_host::registries::llm::Adapter for Capture {
                fn model_info(&self, _: &str, _: &str) -> Result<ModelInfo, String> {
                    Ok(ModelInfo {
                        default_max_tokens: Some(512),
                        reasoning: Some(ReasoningInfo {
                            efforts: vec!["low".into(), "high".into()],
                            default_effort: Some("low".into()),
                        }),
                        ..ModelInfo::default()
                    })
                }
                fn stream(&self, options: GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
                    self.0.lock().unwrap().push(options.body.clone());
                    Box::new(crate::plugin_host::registries::llm::Chunks(
                        vec![json!({"type": "finish", "reason": {"kind": "stop"}})].into(),
                    ))
                }
            }
            let host = host();
            let bodies = Arc::new(Mutex::new(Vec::new()));
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let _adapter = llm
                .register_adapter(&host.ctx, vec!["cap".into()], Arc::new(Capture(bodies.clone())))
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("c1", &cwd, "cap", "m").await.unwrap();
            let controls = |body: &Value| (body["reasoningEffort"].clone(), body["maxTokens"].clone());
            let headers = || -> Vec<Value> {
                agent
                    .session()
                    .logical_events()
                    .unwrap()
                    .iter()
                    .map(|text| serde_json::from_str::<Value>(text).unwrap())
                    .filter(|event| event["type"] == "request/header")
                    .map(|event| event["data"]["header"].clone())
                    .collect()
            };
            agent.followup(reminder("one")).unwrap();
            agent.when_idle().await;
            assert_eq!(controls(&bodies.lock().unwrap()[0]), (json!("low"), json!(512)));
            let header = headers().last().cloned().unwrap();
            assert_eq!(header["adapterDefaults"], json!({"reasoningEffort": true, "maxTokens": true}));
            assert_eq!(header["config"]["reasoningEffort"], "low");
            // Ask A5: the latest bound request route.
            assert_eq!(
                AgentHandle::request_context(&*agent).map(|context| context["provider"].clone()),
                Some(json!("cap"))
            );
            let select = |effort: &str| ModelSelection {
                provider: "cap".into(),
                model: "m".into(),
                reasoning_effort: Some(effort.into()),
            };
            agent.select_model(&select("high")).unwrap();
            agent.followup(reminder("two")).unwrap();
            agent.when_idle().await;
            assert_eq!(controls(&bodies.lock().unwrap()[1]), (json!("high"), json!(512)));
            assert_eq!(headers().last().unwrap()["adapterDefaults"], json!({"maxTokens": true}));
            agent.select_model(&select("max")).unwrap();
            agent.followup(reminder("three")).unwrap();
            agent.when_idle().await;
            assert_eq!(bodies.lock().unwrap().len(), 2, "an unsupported effort is not sent");
            // An explicit maxTokens seeds the first request, then persists
            // through the logged header (not re-filled by the model).
            let explicit = host
                .agents()
                .create_with(
                    &host.ctx,
                    CreateAgentOptions {
                        session_id: "c2".into(),
                        meta: AgentMeta { cwd: Some(cwd.clone()), ..AgentMeta::default() },
                        agent_options: AgentOptions {
                            provider: Some("cap".into()),
                            model: Some("m".into()),
                            max_tokens: Some(64),
                            ..AgentOptions::default()
                        },
                        ..CreateAgentOptions::default()
                    },
                )
                .await
                .unwrap();
            for text in ["four", "five"] {
                explicit.followup(reminder(text)).unwrap();
                explicit.when_idle().await;
            }
            let bodies = bodies.lock().unwrap();
            assert_eq!(bodies.len(), 4);
            assert_eq!((controls(&bodies[2]), controls(&bodies[3])), ((json!("low"), json!(64)), (json!("low"), json!(64))));
        }

        /// Ask 10: a disposed section's retirement reaches the Session that
        /// admitted it, once, through the agent loop's admission.
        #[tokio::test]
        async fn disposed_prompt_sections_retire_in_the_session_log() {
            use crate::plugin_host::registries::system_prompt::*;
            let host = host();
            let fiber = host
                .ctx
                .plugin(
                    package("@deepseek-ai/dsh-system-prompt"),
                    json!({"includeHarnessIdentity": false}),
                    Scope::default(),
                )
                .unwrap();
            assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let _adapter = llm
                .register_adapter(&host.ctx, vec!["turns".into()], Arc::new(Turns(Mutex::default())))
                .unwrap();
            let prompt = host.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
            let section = prompt
                .section_with(
                    &host.ctx,
                    PromptSection {
                        name: "plugin".into(),
                        order: 1.0,
                        text: Text::Static("Plugin instructions.".into()),
                        interpolate: true,
                    },
                    SectionLifecycle {
                        retirement: Some("Plugin instructions no longer apply.".into()),
                        ..SectionLifecycle::default()
                    },
                )
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("r1", &cwd, "turns", "m").await.unwrap();
            agent.followup(reminder("one")).unwrap();
            agent.when_idle().await;
            section.dispose();
            for text in ["two", "three"] {
                agent.followup(reminder(text)).unwrap();
                agent.when_idle().await;
            }
            let plugin: Vec<Value> = agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap())
                .filter(|event| event["type"] == "system/message")
                .flat_map(|event| {
                    let message = &event["data"]["message"];
                    let content = message["content"].clone();
                    message["source"]["sections"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|section| section["name"] == "plugin")
                        .map(move |section| {
                            let index = section["contentIndex"]
                                .as_u64()
                                .or_else(|| section["noticeIndex"][0].as_u64())
                                .unwrap() as usize;
                            json!([section["state"], content[index]["text"]])
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            assert_eq!(
                plugin,
                [
                    json!(["active", "Plugin instructions."]),
                    json!(["retired", "Plugin instructions no longer apply."])
                ]
            );
        }

        /// Blocker 1: racing owners await one teardown, which waits for the
        /// scope's pending cleanup before the writer closes; one disposal event.
        #[tokio::test]
        async fn racing_disposers_share_one_teardown() {
            let host = host();
            let disposed = host.count_disposed();
            let agent = host.create("t1").await.unwrap();
            let (release, gate) = watch::channel(false);
            let (started_tx, mut started) = watch::channel(false);
            let cleaned = Arc::new(AtomicBool::new(false));
            let flag = cleaned.clone();
            agent
                .context()
                .effect_async(move || {
                    Box::pin(async move {
                        started_tx.send_replace(true);
                        let mut gate = gate;
                        let _ = gate.wait_for(|open| *open).await;
                        flag.store(true, Ordering::SeqCst);
                    })
                })
                .unwrap();
            let agents = host.agents();
            let first = tokio::spawn({
                let (agents, agent) = (agents.clone(), agent.clone());
                async move { agents.dispose_agent(&agent).await }
            });
            let second = tokio::spawn({
                let agents = agents.clone();
                async move { agents.dispose("t1").await }
            });
            let _ = started.wait_for(|started| *started).await;
            let settle = tokio::spawn({
                let ctx = host.ctx.clone();
                async move { ctx.root().settle().await }
            });
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert!(!first.is_finished() && !second.is_finished());
            assert!(!settle.is_finished(), "a settler stole the pending cleanup");
            release.send_replace(true);
            first.await.unwrap().unwrap();
            second.await.unwrap().unwrap();
            settle.await.unwrap();
            assert!(cleaned.load(Ordering::SeqCst));
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
            assert!(agents.get("t1").is_none());
        }

        /// Blocker 2: unloading the loop while `agent/created` runs fails
        /// the admitted create once its listener settles; one disposal event.
        #[tokio::test]
        async fn unload_during_created_listener_fails_the_create() {
            let host = host();
            let disposed = host.count_disposed();
            let (release, gate) = watch::channel(false);
            let (entered_tx, mut entered) = watch::channel(false);
            host.ctx
                .on::<AgentCreated>(Arc::new(move |_agent: AgentRef| {
                    let mut gate = gate.clone();
                    entered_tx.send_replace(true);
                    Box::pin(async move {
                        let _ = gate.wait_for(|open| *open).await;
                        Ok(())
                    })
                }))
                .unwrap();
            let creating = tokio::spawn({
                let agents = host.agents();
                let cwd = host._dir.path().to_string_lossy().into_owned();
                async move { agents.create("t2", &cwd, "mock", "mock").await.map(drop) }
            });
            let _ = entered.wait_for(|entered| *entered).await;
            let unloading = tokio::spawn({
                let agents = host.agents();
                async move { agents.unload().await }
            });
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert!(
                !unloading.is_finished(),
                "unload must wait for the admitted create"
            );
            release.send_replace(true);
            assert!(creating.await.unwrap().is_err());
            unloading.await.unwrap().unwrap();
            assert!(host.agents().get("t2").is_none());
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
        }

        /// spine3 blocker 1: unloading the loop starts every teardown at
        /// once. The first agent's cleanup waits for the second agent's
        /// disposal; one-by-one disposal would never reach the second.
        #[tokio::test]
        async fn unload_starts_every_teardown_at_once() {
            let host = host();
            let first = host.create("u1").await.unwrap();
            let _second = host.create("u2").await.unwrap();
            let (gone_tx, gone) = watch::channel(false);
            host.ctx
                .on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
                    if agent.id() == "u2" {
                        gone_tx.send_replace(true);
                    }
                }))
                .unwrap();
            first
                .context()
                .effect_async(move || {
                    let mut gone = gone.clone();
                    Box::pin(async move {
                        let _ = gone.wait_for(|gone| *gone).await;
                    })
                })
                .unwrap();
            let agents = host.agents();
            tokio::time::timeout(Duration::from_secs(5), agents.unload())
                .await
                .expect("unload deadlocked")
                .unwrap();
            assert!(agents.list().is_empty());
        }

        /// Pinned agent-loop index.ts:530: disposal closes the writer, then
        /// announces `agent/disposed` (its listeners still find the Session
        /// bound and read the final log, as session-controller's
        /// `api-session/added` with agentAvailable:false does), then releases
        /// the Session, so `session/disposed` (`api-session/removed`) follows.
        #[tokio::test]
        async fn disposal_closes_then_announces_then_releases() {
            let host = host();
            let agents = host.agents();
            let signals = Arc::new(crate::session_events::SessionSignals::default());
            agents.persistence.live.set_signals(signals.clone()).unwrap();
            let subscription = signals.subscribe();
            let agent = host.create("o1").await.unwrap();
            let session = agent.session.clone();
            // (bound with the final log, writer closed, session/disposed already published)
            let seen = Arc::new(Mutex::new(None::<(bool, bool, bool)>));
            host.ctx
                .on::<AgentDisposed>(Arc::new({
                    let seen = seen.clone();
                    let persistence = agents.persistence.clone();
                    let subscription = subscription.clone();
                    move |agent: &AgentRef| {
                        let id = crate::wire::WireText::from(agent.id().as_str());
                        let bound = persistence
                            .live
                            .agent_session(&id, Some(&session), None)
                            .is_some();
                        let closed = session.observe(|_| ()).is_err();
                        let mut released = false;
                        while let Some(signal) = subscription.try_next() {
                            released |= matches!(
                                signal,
                                crate::session_events::SessionSignal::Disposed { .. }
                            );
                        }
                        *seen.lock().unwrap() = Some((bound, closed, released));
                    }
                }))
                .unwrap();
            agents.dispose("o1").await.unwrap();
            assert_eq!(
                *seen.lock().unwrap(),
                Some((true, true, false)),
                "agent/disposed sees the closed Session still bound, before session/disposed"
            );
            let mut released = false;
            while let Some(signal) = subscription.try_next() {
                released |= matches!(
                    signal,
                    crate::session_events::SessionSignal::Disposed { ref id } if *id == crate::wire::WireText::from("o1")
                );
            }
            assert!(released, "session/disposed follows agent/disposed");
            let id = crate::wire::WireText::from("o1");
            assert!(agents.persistence.live.agent_session(&id, None, None).is_none());
        }

        /// Ask 11: maintenance claims the idle phase; a wake meanwhile stays
        /// queued and starts the driver once it settles; a second claim and a
        /// stale `append_if_seq` are refused; status stays idle.
        #[tokio::test]
        async fn maintenance_holds_waking_input_until_it_settles() {
            let host = host();
            let steps = Arc::new(AtomicUsize::new(0));
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let steps = steps.clone();
                    move |_input: Arc<PreStep>, _next| {
                        steps.fetch_add(1, Ordering::SeqCst);
                        Box::pin(async { Ok(PreStepDecision::Reject) })
                    }
                }))
                .unwrap();
            let agent = host.create("k1").await.unwrap();
            let (release, gate) = watch::channel(false);
            let maintenance = tokio::spawn({
                let agent = agent.clone();
                async move {
                    agent
                        .run_maintenance(|_signal| async move {
                            let mut gate = gate;
                            let _ = gate.wait_for(|open| *open).await;
                            Ok(7)
                        })
                        .await
                }
            });
            while AgentHandle::status(&*agent) == AgentStatusKind::Idle
                && !agent.running.lock().unwrap().maintenance
            {
                tokio::task::yield_now().await;
            }
            let refused = agent.run_maintenance(|_| async { Ok(()) }).await;
            assert!(refused.unwrap_err().contains("already has active work"));
            assert_eq!(AgentHandle::status(&*agent), AgentStatusKind::Idle);
            let seq = agent.seq();
            agent.followup(reminder("held")).unwrap();
            tokio::task::yield_now().await;
            assert_eq!(
                steps.load(Ordering::SeqCst),
                0,
                "a turn started during maintenance"
            );
            assert_eq!(
                agent
                    .append_if_seq(
                        seq,
                        "session/title",
                        json!({"title": "x", "messageSeqs": [], "source": {"kind": "user"}}),
                        None,
                        false
                    )
                    .unwrap(),
                None
            );
            release.send_replace(true);
            assert_eq!(maintenance.await.unwrap().unwrap(), 7);
            agent.when_idle().await;
            assert_eq!(
                steps.load(Ordering::SeqCst),
                1,
                "the held wake did not start a turn"
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// spine4 blocker 1: a create dropped while an `agent/created`
        /// listener is pending does not leave teardown waiting forever.
        #[tokio::test]
        async fn dropped_create_does_not_block_teardown() {
            let host = host();
            let disposed = host.count_disposed();
            let (entered_tx, mut entered) = watch::channel(false);
            host.ctx
                .on::<AgentCreated>(Arc::new(move |_agent: AgentRef| {
                    entered_tx.send_replace(true);
                    Box::pin(std::future::pending::<Result<(), String>>())
                }))
                .unwrap();
            let creating = tokio::spawn({
                let agents = host.agents();
                let cwd = host._dir.path().to_string_lossy().into_owned();
                async move { agents.create("d1", &cwd, "mock", "mock").await.map(drop) }
            });
            let _ = entered.wait_for(|entered| *entered).await;
            creating.abort();
            let _ = creating.await;
            let agents = host.agents();
            tokio::time::timeout(Duration::from_secs(5), agents.unload())
                .await
                .expect("teardown waited on an abandoned publication")
                .unwrap();
            assert!(agents.get("d1").is_none());
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
        }

        /// spine4 blocker 2: a wake from an `agent/created` listener is held
        /// until publication settles; a rejected creation never runs it.
        #[tokio::test]
        async fn wake_during_publication_waits_for_it() {
            let host = host();
            let steps = Arc::new(AtomicUsize::new(0));
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let steps = steps.clone();
                    move |_input: Arc<PreStep>, _next| {
                        steps.fetch_add(1, Ordering::SeqCst);
                        Box::pin(async { Ok(PreStepDecision::Reject) })
                    }
                }))
                .unwrap();
            let agents = host.agents();
            host.ctx
                .on::<AgentCreated>(Arc::new({
                    let agents = agents.clone();
                    move |agent: AgentRef| {
                        let live = agents.get(&agent.id()).unwrap();
                        live.followup(reminder("early")).unwrap();
                        let reject = agent.id() == "w1";
                        Box::pin(async move {
                            tokio::task::yield_now().await;
                            if reject {
                                Err("rejected".to_owned())
                            } else {
                                Ok(())
                            }
                        })
                    }
                }))
                .unwrap();
            assert!(host.create("w1").await.is_err());
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(
                steps.load(Ordering::SeqCst),
                0,
                "a rejected creation ran a turn"
            );
            let kept = host.create("w2").await.unwrap();
            kept.when_idle().await;
            assert_eq!(steps.load(Ordering::SeqCst), 1, "the held wake never ran");
            host.agents().dispose_agent(&kept).await.unwrap();
        }

        /// spine4 blocker 3: root shutdown closes Session writers only after
        /// agent teardown; an agent cleanup still writes through its writer.
        #[tokio::test]
        async fn root_shutdown_keeps_writers_open_through_agent_teardown() {
            let host = host();
            let agent = host.create("o1").await.unwrap();
            let wrote = Arc::new(Mutex::new(None::<Result<u64, String>>));
            agent
                .context()
                .effect_async({
                    let (agent, wrote) = (agent.clone(), wrote.clone());
                    move || {
                        Box::pin(async move {
                            tokio::time::sleep(Duration::from_millis(30)).await;
                            let result = agent.session().flush(None).await.map(|_| 0);
                            *wrote.lock().unwrap() = Some(result);
                        })
                    }
                })
                .unwrap();
            tokio::time::timeout(Duration::from_secs(5), host.ctx.dispose_all())
                .await
                .expect("root shutdown hung");
            let result = wrote.lock().unwrap().take().expect("cleanup ran");
            assert!(result.is_ok(), "writer closed under teardown: {result:?}");
        }

        /// Answers each model call with the next scripted stream.
        struct Turns(Mutex<VecDeque<Vec<Value>>>);
        impl crate::plugin_host::registries::llm::Adapter for Turns {
            fn model_info(
                &self,
                _: &str,
                _: &str,
            ) -> Result<crate::plugin_host::registries::llm::ModelInfo, String> {
                Ok(Default::default())
            }
            fn stream(&self, _: GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
                let next =
                    self.0.lock().unwrap().pop_front().unwrap_or_else(|| {
                        vec![json!({"type": "finish", "reason": {"kind": "stop"}})]
                    });
                Box::new(crate::plugin_host::registries::llm::Chunks(next.into()))
            }
        }

        struct Echo;
        impl crate::plugin_host::registries::tools::ToolHandler for Echo {
            fn execute(
                &self,
                call: crate::plugin_host::registries::tools::ToolInvocation,
            ) -> crate::plugin_host::BoxFuture<
                'static,
                crate::plugin_host::registries::tools::ToolOutcome,
            > {
                Box::pin(async move {
                    crate::plugin_host::registries::tools::ToolOutcome::success(
                        vec![json!({"type": "text", "text": "raw"})],
                        json!({"echo": call.arguments, "initiator": crate::plugin_host::Initiator::current()}),
                    )
                })
            }
            fn finalize_content(
                &self,
                _exec: &crate::plugin_host::registries::tools::ToolExecution,
                outcome: &crate::plugin_host::registries::tools::ToolOutcome,
            ) -> Option<Vec<Value>> {
                let mut content = outcome.content.clone();
                content.push(json!({"type": "text", "text": "final"}));
                Some(content)
            }
        }

        /// Asks 4/5/20/21: one pipeline. Pre-execute denies `blocked` (with
        /// identity, post-execute still runs), post-execute replaces `echo`'s
        /// content and adds a context, finalizeContent runs last, and
        /// `tools/result` sees the final outcome with its canonical value;
        /// `tool/result` persists the error identity but never the value, and
        /// the context reaches the next step.
        #[tokio::test]
        async fn tool_pipeline_runs_policy_body_post_and_final_content() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx
                .plugin(
                    package("@deepseek-ai/dsh-tools"),
                    json!({}),
                    Scope::default(),
                )
                .unwrap();
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let call = |id: &str, name: &str, index: u64| {
                json!({"type": "block-end", "index": index,
                    "block": {"type": "tool-call", "id": id, "name": name, "arguments": "{\"x\":1}"}})
            };
            let _adapter = llm
                .register_adapter(
                    &host.ctx,
                    vec!["turns".into()],
                    Arc::new(Turns(Mutex::new(VecDeque::from([
                        vec![
                            call("c1", "echo", 0),
                            call("c2", "blocked", 1),
                            json!({"type": "finish", "reason": {"kind": "tool-calls"}}),
                        ],
                        vec![json!({"type": "finish", "reason": {"kind": "stop"}})],
                    ])))),
                )
                .unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            for name in ["echo", "blocked"] {
                tools
                    .register(
                        &host.ctx,
                        ToolDefinition {
                            name: name.into(),
                            description: name.into(),
                            parameters: json!({"type": "object"}),
                            defer_loading: false,
                        },
                        Some(Arc::new(Echo)),
                    )
                    .unwrap();
            }
            host.ctx
                .on::<ToolsPreExecute>(Arc::new(|exec: Arc<ToolExecution>, next| {
                    Box::pin(async move {
                        if exec.name == "blocked" {
                            return Ok(PreToolDecision::Deny {
                                reason: "not allowed".into(),
                                info: Some(ToolErrorInfo {
                                    name: "PolicyError".into(),
                                    code: "DENIED".into(),
                                    reason: None,
                                }),
                            });
                        }
                        next().await
                    })
                }))
                .unwrap();
            let posts = Arc::new(Mutex::new(Vec::<(String, bool)>::new()));
            host.ctx
                .on::<ToolsPostExecute>(Arc::new({
                    let posts = posts.clone();
                    move |input: Arc<PostExecute>, next| {
                        posts
                            .lock()
                            .unwrap()
                            .push((input.exec.name.clone(), input.result.is_error));
                        let echo = input.exec.name == "echo";
                        Box::pin(async move {
                            if echo {
                                return Ok(PostToolDecision::Accept {
                                    content: Some(vec![json!({"type": "text", "text": "posted"})]),
                                    value: None,
                                    additional_contexts: vec![reminder("CTX-TOKEN-7")],
                                });
                            }
                            next().await
                        })
                    }
                }))
                .unwrap();
            let results = Arc::new(Mutex::new(Vec::<(
                String,
                Vec<Value>,
                Option<Value>,
                Option<String>,
            )>::new()));
            host.ctx
                .on::<ToolsResult>(Arc::new({
                    let results = results.clone();
                    move |exec: &ToolExecution, outcome: &ToolOutcome| {
                        results.lock().unwrap().push((
                            exec.name.clone(),
                            outcome.content.clone(),
                            outcome.value.clone(),
                            outcome
                                .error
                                .as_ref()
                                .and_then(|e| e.info.as_ref())
                                .map(|i| i.code.clone()),
                        ));
                    }
                }))
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host
                .agents()
                .create("p1", &cwd, "turns", "m")
                .await
                .unwrap();
            agent.followup(reminder("go")).unwrap();
            agent.when_idle().await;
            assert_eq!(
                *posts.lock().unwrap(),
                [("echo".to_owned(), false), ("blocked".to_owned(), true)]
            );
            let results = results.lock().unwrap().clone();
            assert_eq!(results.len(), 2);
            assert_eq!(
                results[0].1,
                vec![
                    json!({"type": "text", "text": "posted"}),
                    json!({"type": "text", "text": "final"})
                ]
            );
            // Ask 13: the tool ran under the driver's initiator.
            assert_eq!(
                results[0].2,
                Some(json!({"echo": {"x": 1}, "initiator": "p1"}))
            );
            assert_eq!(
                results[1].1[0],
                json!({"type": "text", "text": "Error: not allowed"})
            );
            assert_eq!(results[1].3.as_deref(), Some("DENIED"));
            let events: Vec<Value> = agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str(text).unwrap())
                .collect();
            let tool_results: Vec<&Value> = events
                .iter()
                .filter(|e| e["type"] == "tool/result")
                .collect();
            assert_eq!(tool_results.len(), 2);
            assert!(tool_results[0]["data"].get("value").is_none());
            // tool/call keeps the raw arguments text; the body saw it parsed.
            let first_call = events.iter().find(|e| e["type"] == "tool/call").unwrap();
            assert_eq!(first_call["data"]["arguments"], json!("{\"x\":1}"));
            assert_eq!(
                tool_results[1]["data"]["error"],
                json!({"name": "PolicyError", "code": "DENIED"})
            );
            // The post-execute context was claimed by the next step.
            let last_result = events
                .iter()
                .rposition(|e| e["type"] == "tool/result")
                .unwrap();
            let after = serde_json::to_string(&events[last_result..]).unwrap();
            assert!(
                after.contains("CTX-TOKEN-7"),
                "the additional context never reached the next step"
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Ask 7: `create_with` builds the header from `meta`, runs `setup`
        /// with the agent-scoped context before the agent is listed and
        /// announced, and ties the agent to its owner: ending the owner
        /// disposes the agent and withdraws the setup's registrations.
        #[tokio::test]
        async fn create_with_runs_setup_scoped_to_an_owner() {
            let host = host();
            let disposed = host.count_disposed();
            let owner_fiber = host
                .ctx
                .plugin(Arc::new(AgentScope), Value::Null, Scope::default())
                .unwrap();
            let owner = host.ctx.for_fiber(owner_fiber.clone());
            let heard = Arc::new(AtomicUsize::new(0));
            let listed_in_setup = Arc::new(AtomicBool::new(true));
            let announced = Arc::new(AtomicBool::new(false));
            host.ctx
                .on::<AgentCreated>(Arc::new({
                    let announced = announced.clone();
                    move |_agent: AgentRef| {
                        announced.store(true, Ordering::SeqCst);
                        Box::pin(async { Ok(()) })
                    }
                }))
                .unwrap();
            let setup: AgentSetup = {
                let (heard, listed, agents) =
                    (heard.clone(), listed_in_setup.clone(), host.agents());
                Box::new(move |ctx: Context, agent: AgentRef| {
                    listed.store(agents.get(&agent.id()).is_some(), Ordering::SeqCst);
                    let heard = heard.clone();
                    let result = ctx
                        .on::<SessionEvent>(Arc::new(move |_: &AgentRef, _: &Value| {
                            heard.fetch_add(1, Ordering::SeqCst);
                        }))
                        .map(drop);
                    Box::pin(async move { result })
                })
            };
            let agent = host
                .agents()
                .create_with(
                    &owner,
                    CreateAgentOptions {
                        session_id: "o2".into(),
                        meta: AgentMeta {
                            cwd: Some(host._dir.path().to_string_lossy().into_owned()),
                            parent_session: Some("parent".into()),
                            origin: Some("subagent".into()),
                            delegation_depth: 2,
                            agent_preset: Some("preset".into()),
                            ..AgentMeta::default()
                        },
                        agent_options: AgentOptions {
                            provider: Some("mock".into()),
                            model: Some("mock".into()),
                            subagent_depth: Some(2),
                            ..AgentOptions::default()
                        },
                        setup: Some(setup),
                        ..CreateAgentOptions::default()
                    },
                )
                .await
                .unwrap();
            assert!(
                !listed_in_setup.load(Ordering::SeqCst),
                "listed before setup ran"
            );
            assert!(announced.load(Ordering::SeqCst));
            let header = AgentHandle::header(&*agent);
            assert_eq!(
                (
                    header["parentSession"].clone(),
                    header["origin"].clone(),
                    header["delegationDepth"].clone(),
                    header["agentPreset"].clone()
                ),
                (
                    json!("parent"),
                    json!("subagent"),
                    json!(2),
                    json!("preset")
                )
            );
            assert_eq!(AgentHandle::options(&*agent).subagent_depth, Some(2));
            agent
                .append(
                    "session/title",
                    json!({"title": "t", "messageSeqs": [], "source": {"kind": "user"}}),
                    None,
                    false,
                )
                .unwrap();
            assert_eq!(
                heard.load(Ordering::SeqCst),
                1,
                "the setup listener is agent-scoped and live"
            );
            owner_fiber.stop_and_settle(&owner).await;
            assert!(
                host.agents().get("o2").is_none(),
                "the owner's end did not dispose the agent"
            );
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
        }

        /// Ask 7: a failing setup rolls the creation back.
        #[tokio::test]
        async fn failing_setup_rolls_back() {
            let host = host();
            let disposed = host.count_disposed();
            let setup: AgentSetup = Box::new(|_ctx: Context, _agent: AgentRef| {
                Box::pin(async { Err("setup failed".to_owned()) })
            });
            let result = host
                .agents()
                .create_with(
                    &host.ctx,
                    CreateAgentOptions {
                        session_id: "f1".into(),
                        meta: AgentMeta {
                            cwd: Some(host._dir.path().to_string_lossy().into_owned()),
                            ..AgentMeta::default()
                        },
                        agent_options: AgentOptions {
                            provider: Some("mock".into()),
                            model: Some("mock".into()),
                            ..AgentOptions::default()
                        },
                        setup: Some(setup),
                        ..CreateAgentOptions::default()
                    },
                )
                .await;
            assert_eq!(result.err().as_deref(), Some("setup failed"));
            assert!(host.agents().get("f1").is_none());
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
        }

        /// Ask 7: the model selection is the options' route until one is
        /// recorded; recording the same selection again appends nothing.
        #[tokio::test]
        async fn model_selection_records_and_reads_back() {
            let host = host();
            let agent = host.create("s7").await.unwrap();
            let route = ModelSelection {
                provider: "mock".into(),
                model: "mock".into(),
                reasoning_effort: None,
            };
            assert_eq!(AgentHandle::model_current(&*agent), Some(route));
            let chosen = ModelSelection {
                provider: "other".into(),
                model: "big".into(),
                reasoning_effort: Some("high".into()),
            };
            AgentHandle::model_select(&*agent, &chosen).unwrap();
            let seq = agent.seq();
            AgentHandle::model_select(&*agent, &chosen).unwrap();
            assert_eq!(
                agent.seq(),
                seq,
                "an unchanged selection was appended again"
            );
            assert_eq!(AgentHandle::model_current(&*agent), Some(chosen));
            assert!(AgentHandle::flush(&*agent).await.unwrap());
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Ask 7: a seeded child starts with the seed and owns the tagged
        /// marker at its inherited cut.
        #[tokio::test]
        async fn seeded_create_marks_the_inherited_cut() {
            let host = host();
            let seed = vec![
                json!({"type": "session/title", "seq": 0, "time": 1, "data": {"title": "a", "messageSeqs": [], "source": {"kind": "user"}}}),
                json!({"type": "session/title", "seq": 1, "time": 2, "data": {"title": "b", "messageSeqs": [], "source": {"kind": "user"}}}),
            ];
            let agent = host
                .agents()
                .create_with(
                    &host.ctx,
                    CreateAgentOptions {
                        session_id: "k7".into(),
                        meta: AgentMeta {
                            cwd: Some(host._dir.path().to_string_lossy().into_owned()),
                            parent_session: Some("parent".into()),
                            is_seeded: true,
                            ..AgentMeta::default()
                        },
                        inherited_event_count: Some(2),
                        seed: Some(seed),
                        parent_source: Some(("parent".into(), 0)),
                        agent_options: AgentOptions {
                            provider: Some("mock".into()),
                            model: Some("mock".into()),
                            ..AgentOptions::default()
                        },
                        ..CreateAgentOptions::default()
                    },
                )
                .await
                .unwrap();
            let events = AgentHandle::snapshot_events(&*agent, 0, None);
            assert_eq!(events.len(), 3);
            assert_eq!(events[1]["data"]["title"], "b");
            assert_eq!(
                (events[2]["type"].clone(), events[2]["data"].clone()),
                (json!("session/end-seed"), json!({"inherited": true}))
            );
            assert_eq!(AgentHandle::inherited_event_count(&*agent), 2);
            assert_eq!(
                host.agents().turn_boundary_of("k7"),
                Some(Default::default())
            );
            assert!(host.agents().turn_boundary_of("absent").is_none());
            host.agents().dispose_agent(&agent).await.unwrap();
            // Ask 8: the durable log answers stat and ranged reads.
            let persistence = host
                .ctx
                .get::<SessionPersistence>("sessionPersistence")
                .unwrap();
            let stat = persistence.stat("k7").unwrap().expect("a stored session");
            assert_eq!(stat["header"]["id"], "k7");
            assert_eq!(stat["formatStatus"], "current");
            assert_eq!(stat["location"]["kind"], "jsonl");
            assert!(stat["revision"]
                .as_str()
                .is_some_and(|r| r.split(':').count() == 5));
            // Revision and size come from one stat snapshot: the token's third field is the size.
            let path = stat["location"]["path"].as_str().unwrap();
            assert_eq!(stat["sizeBytes"].as_u64(), Some(std::fs::metadata(path).unwrap().len()));
            assert_eq!(
                stat["revision"].as_str().unwrap().split(':').nth(2),
                Some(stat["sizeBytes"].to_string().as_str())
            );
            assert!(persistence.stat("absent").unwrap().is_none());
            let (header, events) = persistence.read_events("k7", 1, 2).unwrap();
            assert_eq!(header["id"], "k7");
            assert_eq!(events.len(), 2);
            assert_eq!(events[0]["data"]["title"], "b");
            assert_eq!(events[1]["type"], "session/end-seed");
            assert!(persistence.read_events("absent", 0, 1).is_err());
        }

        /// Ask 34: a fiber's listeners stay registered until its newer
        /// asynchronous disposer settles.
        #[tokio::test]
        async fn listeners_outlive_a_pending_async_disposer() {
            let host = host();
            let fiber = host
                .ctx
                .plugin(Arc::new(AgentScope), Value::Null, Scope::default())
                .unwrap();
            let scoped = host.ctx.for_fiber(fiber.clone());
            scoped
                .on::<AgentStatus>(Arc::new(|_: &AgentRef, _: &str| {}))
                .unwrap();
            let (release, gate) = watch::channel(false);
            scoped
                .effect_async(move || {
                    let mut gate = gate;
                    Box::pin(async move {
                        let _ = gate.wait_for(|open| *open).await;
                    })
                })
                .unwrap();
            let before = host.ctx.listeners_for::<AgentStatus>("any").len();
            fiber.stop(&scoped);
            tokio::task::yield_now().await;
            assert_eq!(
                host.ctx.listeners_for::<AgentStatus>("any").len(),
                before,
                "a listener was removed before the async disposer settled"
            );
            release.send_replace(true);
            host.ctx.root().settle().await;
            assert_eq!(
                host.ctx.listeners_for::<AgentStatus>("any").len(),
                before - 1
            );
        }

        /// A tool whose body answers fixed text and whose classifier and
        /// output schema are set (packages/core/tools registry-composition
        /// spec `tool()`); it records the execution it ran under.
        struct Reply {
            text: &'static str,
            parallel: bool,
            seen: Arc<Mutex<Vec<(Option<String>, String, bool)>>>,
        }
        impl Reply {
            fn new(text: &'static str) -> Arc<Self> {
                Arc::new(Self { text, parallel: false, seen: Arc::default() })
            }
        }
        impl crate::plugin_host::registries::tools::ToolHandler for Reply {
            fn execute(
                &self,
                _call: crate::plugin_host::registries::tools::ToolInvocation,
            ) -> crate::plugin_host::BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
                unreachable!("the pipeline calls execute_in")
            }
            fn execute_in(
                &self,
                _call: crate::plugin_host::registries::tools::ToolInvocation,
                scope: crate::plugin_host::registries::tools::ToolScope,
            ) -> crate::plugin_host::BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
                self.seen.lock().unwrap().push((
                    scope.exec.parent.clone(),
                    scope.exec.root_call_id.clone(),
                    scope.tool_step.is_some(),
                ));
                let text = self.text;
                Box::pin(async move {
                    crate::plugin_host::registries::tools::ToolOutcome::success(
                        vec![json!({"type": "text", "text": text})],
                        json!(text),
                    )
                })
            }
            fn is_concurrency_safe(&self, _args: &Value) -> bool {
                self.parallel
            }
            fn output_schema(&self) -> Option<Value> {
                Some(json!({"type": "string"}))
            }
        }

        fn tool_definition(name: &str) -> crate::plugin_host::registries::tools::ToolDefinition {
            crate::plugin_host::registries::tools::ToolDefinition {
                name: name.into(),
                description: format!("tool {name}"),
                parameters: json!({"type": "object", "properties": {}}),
                defer_loading: false,
            }
        }

        /// A root offering fixed entries; it reads the registrations it
        /// binds through `Tools::registrations`, as `include` receives them.
        struct ProgramRoot {
            entries: Vec<crate::plugin_host::registries::tools::ToolEntry>,
            tools: std::sync::Weak<crate::plugin_host::registries::tools::Tools>,
            received: Mutex<Vec<Vec<String>>>,
        }
        impl crate::plugin_host::registries::tools::ToolRoot for ProgramRoot {
            fn entries(&self, agent: Option<&str>) -> Vec<crate::plugin_host::registries::tools::ToolEntry> {
                if let Some(tools) = self.tools.upgrade() {
                    let names = tools.registrations(agent).into_iter().map(|entry| entry.definition.name).collect();
                    self.received.lock().unwrap().push(names);
                }
                self.entries.clone()
            }
        }

        /// A root offering the registrations as entries (a native root).
        struct NativeRoot(std::sync::Weak<crate::plugin_host::registries::tools::Tools>);
        impl crate::plugin_host::registries::tools::ToolRoot for NativeRoot {
            fn entries(&self, agent: Option<&str>) -> Vec<crate::plugin_host::registries::tools::ToolEntry> {
                self.0.upgrade().map(|tools| tools.registrations(agent)).unwrap_or_default()
            }
        }

        fn tool_results(agent: &Agent) -> Vec<Value> {
            agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap())
                .filter(|event| event["type"] == "tool/result")
                .map(|event| event["data"].clone())
                .collect()
        }

        fn model_call(id: &str, name: &str) -> Value {
            json!({"id": id, "name": name, "arguments": "{}"})
        }

        /// A model-requested call's `exec.signal` is its activity's own
        /// channel: `agent.cancel` fires it, and the call's `abort_signal`
        /// aborts within the cancel; the next turn's calls get a fresh one.
        #[tokio::test]
        async fn a_cancelled_turn_fires_its_tool_calls_signal() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let call = json!({"type": "block-end", "index": 0,
                "block": {"type": "tool-call", "id": "c1", "name": "hold", "arguments": "{}"}});
            let turn = vec![call, json!({"type": "finish", "reason": {"kind": "tool-calls"}})];
            let _adapter = llm
                .register_adapter(
                    &host.ctx,
                    vec!["turns".into()],
                    Arc::new(Turns(Mutex::new(VecDeque::from([turn.clone(), turn])))),
                )
                .unwrap();
            struct Hold(Arc<Mutex<Vec<(bool, bool, bool, bool)>>>);
            impl ToolHandler for Hold {
                fn execute(&self, call: ToolInvocation) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
                    let seen = self.0.clone();
                    Box::pin(async move {
                        let sync = call.abort_signal("tool call aborted");
                        let own = call.agent.activity_signal(&call.signal).is_some();
                        let fresh = !*call.signal.borrow();
                        call.agent.cancel(CancelCause::User, true).unwrap();
                        let within = sync.aborted();
                        let mut signal = call.signal.clone();
                        let fired = tokio::time::timeout(
                            std::time::Duration::from_secs(5),
                            crate::plugin_host::registries::aborted(&mut signal),
                        )
                        .await
                        .is_ok();
                        seen.lock().unwrap().push((own, fresh, within, fired));
                        ToolOutcome::success(vec![json!({"type": "text", "text": "held"})], json!("held"))
                    })
                }
            }
            let seen = Arc::new(Mutex::new(Vec::new()));
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            tools.register(&host.ctx, tool_definition("hold"), Some(Arc::new(Hold(seen.clone())))).unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("h1", &cwd, "turns", "m").await.unwrap();
            for text in ["first", "second"] {
                agent.followup(reminder(text)).unwrap();
                agent.when_idle().await;
            }
            assert_eq!(*seen.lock().unwrap(), [(true, true, true, true), (true, true, true, true)]);
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// registry-composition.spec.ts "selects the nearest root and keeps an
        /// unloaded root unavailable", "fails as UNKNOWN_TOOL before policy,
        /// approval, guards, and wrappers", "declares and runs the tools a
        /// native root's scope sees": a selected root answers the step's
        /// declarations and the model request; a registration it binds only
        /// in programs is refused before policy, naming the callable entries;
        /// an unloaded root stays selected as unavailable until replaced.
        #[tokio::test]
        async fn a_selected_root_answers_steps_and_refuses_program_bindings() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let call = |id: &str, name: &str, index: u64| {
                json!({"type": "block-end", "index": index,
                    "block": {"type": "tool-call", "id": id, "name": name, "arguments": "{}"}})
            };
            let requested = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
            struct Recording(Arc<Mutex<Vec<Vec<String>>>>, Turns);
            impl crate::plugin_host::registries::llm::Adapter for Recording {
                fn model_info(&self, p: &str, m: &str) -> Result<crate::plugin_host::registries::llm::ModelInfo, String> {
                    self.1.model_info(p, m)
                }
                fn stream(&self, options: GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
                    let names = options.body["tools"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
                        .collect();
                    self.0.lock().unwrap().push(names);
                    self.1.stream(options)
                }
            }
            let _adapter = llm
                .register_adapter(
                    &host.ctx,
                    vec!["turns".into()],
                    Arc::new(Recording(
                        requested.clone(),
                        Turns(Mutex::new(VecDeque::from([
                            vec![
                                call("c1", "program", 0),
                                call("c2", "read", 1),
                                json!({"type": "finish", "reason": {"kind": "tool-calls"}}),
                            ],
                            vec![json!({"type": "finish", "reason": {"kind": "stop"}})],
                        ]))),
                    )),
                )
                .unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let read = Reply::new("ran:read");
            tools.register(&host.ctx, tool_definition("read"), Some(read.clone())).unwrap();
            let policy = Arc::new(Mutex::new(Vec::<String>::new()));
            host.ctx
                .on::<ToolsPreExecute>(Arc::new({
                    let policy = policy.clone();
                    move |exec: Arc<ToolExecution>, next| {
                        policy.lock().unwrap().push(format!("pre:{}", exec.name));
                        Box::pin(async move { next().await })
                    }
                }))
                .unwrap();
            let program = Reply::new("ran:program");
            let root = std::rc::Rc::new(ProgramRoot {
                entries: vec![ToolEntry::new(tool_definition("program"), Some(program.clone()))],
                tools: Arc::downgrade(&tools),
                received: Mutex::default(),
            });
            let selection = tools.set_root(&host.ctx, root.clone()).unwrap();
            assert_eq!(
                tools.set_root(&host.ctx, root.clone()).err().as_deref(),
                Some("Only one root tool registry may be installed in each scope")
            );
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("p1", &cwd, "turns", "m").await.unwrap();
            let step = tools.capture_step("p1").unwrap();
            assert_eq!(step.agent(), "p1");
            assert_eq!(step.definitions().iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["program"]);
            assert!(tools.entry_for("read", Some("p1")).unwrap().is_none());
            assert_eq!(root.received.lock().unwrap().last().unwrap(), &["read"]);
            agent.followup(reminder("go")).unwrap();
            agent.when_idle().await;
            // The model step declared the root's entry only.
            assert_eq!(requested.lock().unwrap()[0], ["program"]);
            let results = tool_results(&agent);
            assert_eq!(results[0]["message"]["content"][0]["text"], "ran:program");
            assert_eq!(
                results[1]["message"]["content"][0]["text"],
                "Error: unknown tool \"read\"; tools you can call directly: program"
            );
            assert_eq!(results[1]["error"], json!({"name": "ToolNotFoundError", "code": "UNKNOWN_TOOL"}));
            // The refusal ran no policy; the root's entry did, under its step.
            assert_eq!(*policy.lock().unwrap(), ["pre:program"]);
            assert_eq!(*program.seen.lock().unwrap(), [(None, "c1".to_owned(), true)]);
            assert!(read.seen.lock().unwrap().is_empty());
            // A name nothing registers runs policy and fails at dispatch.
            let signal = crate::plugin_host::registries::never();
            tools.execute(&agent.handle(), 9, 1, &[model_call("g", "ghost")], &signal).await.unwrap();
            assert_eq!(tool_results(&agent)[2]["message"]["content"][0]["text"], "Error: unknown tool \"ghost\"");
            assert_eq!(policy.lock().unwrap().last().unwrap(), "pre:ghost");
            // Unloaded: still selected, unavailable.
            selection.dispose();
            assert_eq!(tools.capture_step("p1").err().as_deref(), Some(TOOL_REGISTRY_UNAVAILABLE));
            assert_eq!(
                tools.execute(&agent.handle(), 9, 2, &[model_call("r", "read")], &signal).await.err().as_deref(),
                Some(TOOL_REGISTRY_UNAVAILABLE)
            );
            assert!(tools.definitions_for("p1").is_empty());
            // A replacement root receives the same registrations.
            let _native = tools.set_root(&host.ctx, std::rc::Rc::new(NativeRoot(Arc::downgrade(&tools)))).unwrap();
            assert_eq!(
                tools.capture_step("p1").unwrap().definitions().iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
                ["read"]
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// registry-composition.spec.ts "executes only the definitions a step
        /// declared", "names only the step's declarations that the batch's
        /// root still offers".
        #[tokio::test]
        async fn a_step_runs_only_the_entries_it_declared() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let agent = host.create("ta").await.unwrap();
            let scope = host.agents().context_of("ta").unwrap();
            let old = tools.register(&scope, tool_definition("swap"), Some(Reply::new("old"))).unwrap();
            let step = tools.capture_step("ta").unwrap();
            assert!(step.declares(&tools.entry_for("swap", Some("ta")).unwrap().unwrap()));
            old.dispose();
            let _new = tools.register(&scope, tool_definition("swap"), Some(Reply::new("new"))).unwrap();
            let _later = tools.register(&scope, tool_definition("later"), Some(Reply::new("ran:later"))).unwrap();
            assert!(!step.declares(&tools.entry_for("swap", Some("ta")).unwrap().unwrap()));
            let signal = crate::plugin_host::registries::never();
            let calls = [model_call("s", "swap"), model_call("l", "later")];
            tools.execute_step(&agent.handle(), 1, 1, &calls, &signal, Some(step)).await.unwrap();
            let next = tools.capture_step("ta").unwrap();
            tools.execute_step(&agent.handle(), 1, 2, &calls, &signal, Some(next)).await.unwrap();
            let texts: Vec<Value> = tool_results(&agent)
                .iter()
                .map(|data| data["error"]["code"].as_str().map_or_else(|| data["message"]["content"][0]["text"].clone(), |code| json!(code)))
                .collect();
            assert_eq!(texts, [json!("UNKNOWN_TOOL"), json!("UNKNOWN_TOOL"), json!("new"), json!("ran:later")]);
            // The step's declarations count only while the root still offers them.
            let other = ToolEntry::new(tool_definition("other"), Some(Reply::new("ran:other")));
            let read = ToolEntry::new(tool_definition("read"), Some(Reply::new("ran:read")));
            let _global = tools.register(&host.ctx, tool_definition("read"), Some(Reply::new("ran:read"))).unwrap();
            let step = ToolStep::new("ta", vec![read, other.clone()]);
            let _root = tools
                .set_root(&scope, std::rc::Rc::new(ProgramRoot { entries: vec![other], tools: Arc::downgrade(&tools), received: Mutex::default() }))
                .unwrap();
            tools.execute_step(&agent.handle(), 1, 3, &[model_call("r", "read")], &signal, Some(step)).await.unwrap();
            assert_eq!(
                tool_results(&agent).last().unwrap()["message"]["content"][0]["text"],
                "Error: unknown tool \"read\"; tools you can call directly: other"
            );
            // An accepted batch settles through the root it started with,
            // even once that root unloads during the batch.
            struct Unload(Arc<Mutex<Option<crate::plugin_host::Effect>>>);
            impl ToolHandler for Unload {
                fn execute(&self, _call: ToolInvocation) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
                    if let Some(selection) = self.0.lock().unwrap().take() {
                        selection.dispose();
                    }
                    Box::pin(async { ToolOutcome::success(vec![json!({"type": "text", "text": "unloaded"})], json!(null)) })
                }
            }
            let slot = Arc::new(Mutex::new(None));
            let entries = vec![
                ToolEntry::new(tool_definition("unload"), Some(Arc::new(Unload(slot.clone())))),
                ToolEntry::new(tool_definition("after"), Some(Reply::new("ran:after"))),
            ];
            let other_agent = host.create("tb").await.unwrap();
            let other_scope = host.agents().context_of("tb").unwrap();
            *slot.lock().unwrap() = Some(
                tools
                    .set_root(&other_scope, std::rc::Rc::new(ProgramRoot { entries, tools: Arc::downgrade(&tools), received: Mutex::default() }))
                    .unwrap(),
            );
            let step = tools.capture_step("tb").unwrap();
            tools
                .execute_step(&other_agent.handle(), 1, 1, &[model_call("u", "unload"), model_call("a", "after")], &signal, Some(step))
                .await
                .unwrap();
            assert_eq!(tool_results(&other_agent)[1]["message"]["content"][0]["text"], "ran:after");
            assert_eq!(tools.capture_step("tb").err().as_deref(), Some(TOOL_REGISTRY_UNAVAILABLE));
            host.agents().dispose_agent(&other_agent).await.unwrap();
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// The staged pipeline for nested (program) calls (pipeline.ts
        /// prepare/dispatch/complete): policy, the body and tools/result see
        /// the parent and root call ids and the step; no tool/call or
        /// tool/result is recorded; the classifier is fail-closed.
        #[tokio::test]
        async fn nested_calls_run_the_staged_pipeline_without_session_events() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let agent = host.create("ta").await.unwrap();
            let seen = Arc::new(Mutex::new(Vec::<String>::new()));
            host.ctx
                .on::<ToolsPreExecute>(Arc::new({
                    let seen = seen.clone();
                    move |exec: Arc<ToolExecution>, next| {
                        seen.lock().unwrap().push(format!("pre:{}:{:?}:{}", exec.call_id, exec.parent, exec.root_call_id));
                        Box::pin(async move { next().await })
                    }
                }))
                .unwrap();
            host.ctx
                .on::<ToolsPostExecute>(Arc::new({
                    let seen = seen.clone();
                    move |input: Arc<PostExecute>, next| {
                        seen.lock().unwrap().push(format!("post:{}", input.exec.call_id));
                        Box::pin(async move { next().await })
                    }
                }))
                .unwrap();
            host.ctx
                .on::<ToolsResult>(Arc::new({
                    let seen = seen.clone();
                    move |exec: &ToolExecution, outcome: &ToolOutcome| {
                        seen.lock().unwrap().push(format!("result:{}:{}", exec.call_id, outcome.is_error));
                    }
                }))
                .unwrap();
            let body = Arc::new(Reply { text: "v", parallel: true, seen: Arc::default() });
            let entry = ToolEntry::new(tool_definition("probe"), Some(body.clone()));
            assert_eq!(execution_mode(Some(&entry), &json!({})), ExecutionMode::Parallel);
            assert_eq!(execution_mode(None, &json!({})), ExecutionMode::Exclusive);
            let exclusive = ToolEntry::new(tool_definition("x"), Some(Reply::new("x")));
            assert_eq!(execution_mode(Some(&exclusive), &json!({})), ExecutionMode::Exclusive);
            assert_eq!(body.output_schema(), Some(json!({"type": "string"})));
            let before = agent.session().logical_events().unwrap().len();
            let step = tools.capture_step("ta").unwrap();
            let nested = |id: &str, entry: Option<ToolEntry>| {
                let agent = agent.handle();
                let tools = tools.clone();
                let step = step.clone();
                let id = id.to_owned();
                async move {
                    let call = ToolCall {
                        agent,
                        parent: Some("run".into()),
                        root_call_id: Some("root".into()),
                        turn: 1,
                        step: 1,
                        call_id: id.clone(),
                        name: "probe".into(),
                        arguments: json!({}),
                        call_seq: 0,
                        signal: crate::plugin_host::registries::never(),
                        tool_step: Some(step),
                    };
                    let prepared = tools.prepare(call, entry, None).await;
                    assert!(prepared.dispatches());
                    assert_eq!(prepared.exec().parent.as_deref(), Some("run"));
                    let prepared = tools.dispatch(prepared).await;
                    tools.complete(prepared).await
                }
            };
            let ok = nested("run:ptc:1", Some(entry)).await;
            assert_eq!(ok.content, [json!({"type": "text", "text": "v"})]);
            assert_eq!(ok.value, Some(json!("v")));
            let unknown = nested("run:ptc:2", None).await;
            assert_eq!(unknown.error.as_ref().unwrap().message, "unknown tool \"probe\"");
            assert_eq!(*body.seen.lock().unwrap(), [(Some("run".to_owned()), "root".to_owned(), true)]);
            assert_eq!(
                *seen.lock().unwrap(),
                [
                    "pre:run:ptc:1:Some(\"run\"):root",
                    "post:run:ptc:1",
                    "result:run:ptc:1:false",
                    "pre:run:ptc:2:Some(\"run\"):root",
                    "post:run:ptc:2",
                    "result:run:ptc:2:true",
                ]
            );
            assert_eq!(agent.session().logical_events().unwrap().len(), before);
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// ptc.ts `shapeDispatchLog` and the `tool/ptc-dispatch(-start)`
        /// payloads: a listener reshapes the logged copy; a failing listener
        /// logs the settled content.
        #[tokio::test]
        async fn ptc_dispatch_log_shapes_the_logged_copy_and_contains_failures() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let agent = host.create("ta").await.unwrap();
            let exec = Arc::new(ToolExecution {
                agent: Some(agent.handle()),
                parent: None,
                root_call_id: "c1".into(),
                turn: 1,
                step: 1,
                call_id: "c1".into(),
                name: "run_code".into(),
                arguments: json!({}),
                call_seq: 0,
                signal: crate::plugin_host::registries::never(),
            });
            let dispatch = |content: Vec<Value>| PtcDispatchLog {
                exec: exec.clone(),
                sub_call_id: "c1:ptc:1".into(),
                name: "read".into(),
                is_error: false,
                content,
            };
            let original = vec![json!({"type": "text", "text": "big"})];
            assert_eq!(tools.shape_dispatch_log(dispatch(original.clone())).await, original);
            let listener = host
                .ctx
                .on::<ToolsPtcDispatchLog>(Arc::new(|input: Arc<PtcDispatchLog>, _next| {
                    let name = input.name.clone();
                    Box::pin(async move { Ok(vec![json!({"type": "text", "text": format!("preview of {name}")})]) })
                }))
                .unwrap();
            assert_eq!(
                tools.shape_dispatch_log(dispatch(original.clone())).await,
                [json!({"type": "text", "text": "preview of read"})]
            );
            listener.dispose();
            let _failing = host
                .ctx
                .on::<ToolsPtcDispatchLog>(Arc::new(|_input: Arc<PtcDispatchLog>, _next| {
                    Box::pin(async move { Err("spill failed".to_owned()) })
                }))
                .unwrap();
            assert_eq!(tools.shape_dispatch_log(dispatch(original.clone())).await, original);
            assert_eq!(
                ptc_dispatch_start_data(&exec, "c1:ptc:1", "read", &json!({"a": 1})),
                json!({"rootCallId": "c1", "parentCallId": "c1", "subCallId": "c1:ptc:1", "name": "read", "arguments": {"a": 1}})
            );
            let failed = ToolOutcome {
                meta: Some(json!({"m": 1})),
                ..ToolOutcome::failure("nope", Some(ToolErrorInfo { name: "E".into(), code: "C".into(), reason: None }))
            };
            assert_eq!(
                ptc_dispatch_data(&exec, "c1:ptc:1", "read", &json!({}), &failed, vec![json!({"type": "text", "text": "Error: nope"})]).unwrap(),
                json!({"rootCallId": "c1", "parentCallId": "c1", "subCallId": "c1:ptc:1", "name": "read", "arguments": {},
                    "isError": true, "error": {"name": "E", "code": "C"}, "content": [{"type": "text", "text": "Error: nope"}], "meta": {"m": 1}})
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// system-prompt: a section's text reads the model step its
        /// assembly serves (`AssembleContext.toolStep`); an assembly outside
        /// a model step (an inspection) has none.
        #[tokio::test]
        async fn prompt_sections_read_the_step_their_assembly_serves() {
            use crate::plugin_host::registries::system_prompt::*;
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            host.ctx.plugin(package("@deepseek-ai/dsh-system-prompt"), json!({}), Scope::default()).unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let prompt = host.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
            tools.register(&host.ctx, tool_definition("read"), Some(Reply::new("r"))).unwrap();
            prompt
                .section(
                    &host.ctx,
                    PromptSection {
                        name: "tools:probe".into(),
                        order: 1.0,
                        text: Text::Provided(Arc::new(|context: &AssembleContext| {
                            context
                                .tool_step()
                                .map(|step| format!("declared: {}", step.definitions().iter().map(|d| d.name.clone()).collect::<Vec<_>>().join(",")))
                                .unwrap_or_default()
                        })),
                        interpolate: false,
                    },
                )
                .unwrap();
            let context = AssembleContext { agent: None, provider: "p".into(), model: "m".into() };
            let text = |assembly: Assembly| {
                assembly.sections.iter().find(|s| s.name == "tools:probe").map(|s| s.text.clone()).unwrap_or_default()
            };
            assert_eq!(text(prompt.assemble(&context).unwrap()), "");
            let step = tools.capture_step("ta").unwrap();
            let inside = assemble_for_step(Some(step), || prompt.assemble(&context).unwrap());
            assert_eq!(text(inside), "declared: read");
            assert!(assembling_step().is_none(), "the step is scoped to its assembly");
        }

        /// pipeline.ts `complete`: `projectContent` reshapes the content
        /// post-execute reads (finalizeContent still runs last); a root whose
        /// lookup fails (here: panics) fails only that call, before policy.
        #[tokio::test]
        async fn projected_content_reaches_post_execute_and_root_failures_stay_per_call() {
            use crate::plugin_host::registries::tools::*;
            struct Projected;
            impl ToolHandler for Projected {
                fn execute(&self, _call: ToolInvocation) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
                    Box::pin(async { ToolOutcome::success(vec![json!({"type": "text", "text": "raw"})], json!(1)) })
                }
                fn project_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
                    if exec.call_id == "f" {
                        panic!("projector failed");
                    }
                    assert_eq!(outcome.content, [json!({"type": "text", "text": "raw"})]);
                    Some(vec![json!({"type": "text", "text": "projected"})])
                }
                fn finalize_content(&self, _exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
                    let mut content = outcome.content.clone();
                    content.push(json!({"type": "text", "text": "final"}));
                    Some(content)
                }
            }
            struct Panicking;
            impl ToolRoot for Panicking {
                fn entries(&self, _agent: Option<&str>) -> Vec<ToolEntry> {
                    Vec::new()
                }
                fn entry(&self, name: &str, _agent: Option<&str>) -> Option<ToolEntry> {
                    if name == "boom" {
                        panic!("root lookup failed");
                    }
                    None
                }
            }
            let host = host();
            host.ctx.plugin(package("@deepseek-ai/dsh-tools"), json!({}), Scope::default()).unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let agent = host.create("ta").await.unwrap();
            let posted = Arc::new(Mutex::new(Vec::<Vec<Value>>::new()));
            host.ctx
                .on::<ToolsPostExecute>(Arc::new({
                    let posted = posted.clone();
                    move |input: Arc<PostExecute>, next| {
                        posted.lock().unwrap().push(input.result.content.clone());
                        Box::pin(async move { next().await })
                    }
                }))
                .unwrap();
            let _projected = tools.register(&host.ctx, tool_definition("projected"), Some(Arc::new(Projected))).unwrap();
            let signal = crate::plugin_host::registries::never();
            tools.execute(&agent.handle(), 1, 1, &[model_call("p", "projected")], &signal).await.unwrap();
            assert_eq!(*posted.lock().unwrap(), [vec![json!({"type": "text", "text": "projected"})]]);
            assert_eq!(
                tool_results(&agent)[0]["message"]["content"],
                json!([{"type": "text", "text": "projected"}, {"type": "text", "text": "final"}])
            );
            // A failing projector skips post-execute; finalizeContent still runs.
            tools.execute(&agent.handle(), 1, 2, &[model_call("f", "projected")], &signal).await.unwrap();
            assert_eq!(posted.lock().unwrap().len(), 1);
            assert_eq!(
                tool_results(&agent)[1]["message"]["content"],
                json!([{"type": "text", "text": "Error: tool \"projected\" content projection failed"}, {"type": "text", "text": "final"}])
            );
            let other = host.create("tb").await.unwrap();
            let _root = tools.set_root(&host.agents().context_of("tb").unwrap(), std::rc::Rc::new(Panicking)).unwrap();
            let calls = [model_call("b", "boom"), model_call("q", "quiet")];
            tools.execute(&other.handle(), 1, 1, &calls, &signal).await.unwrap();
            let results = tool_results(&other);
            assert_eq!(results[0]["message"]["content"][0]["text"], "Error: tool \"boom\" lookup failed in the root tool registry");
            assert_eq!(results[1]["message"]["content"][0]["text"], "Error: unknown tool \"quiet\"");
            // The refused call reached no policy.
            assert_eq!(posted.lock().unwrap().len(), 2);
            host.agents().dispose_agent(&other).await.unwrap();
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Ask 24: a tool registered through an agent's context is visible
        /// and callable only for that agent, shadowing a global one.
        #[tokio::test]
        async fn agent_scoped_tools_are_visible_to_their_agent_only() {
            use crate::plugin_host::registries::tools::*;
            let host = host();
            host.ctx
                .plugin(
                    package("@deepseek-ai/dsh-tools"),
                    json!({}),
                    Scope::default(),
                )
                .unwrap();
            let tools = host.ctx.get::<Tools>("tools").unwrap();
            let definition = |description: &str| ToolDefinition {
                name: "probe".into(),
                description: description.into(),
                parameters: json!({"type": "object"}),
                defer_loading: false,
            };
            let a = host.create("ta").await.unwrap();
            let b = host.create("tb").await.unwrap();
            tools
                .register(&host.ctx, definition("global"), None)
                .unwrap();
            tools
                .register(
                    &host
                        .agents()
                        .context_of("ta")
                        .expect("context of a live agent"),
                    definition("scoped"),
                    None,
                )
                .unwrap();
            let seen = |id: &str| -> Vec<String> {
                tools
                    .definitions_for(id)
                    .into_iter()
                    .map(|d| d.description)
                    .collect()
            };
            assert_eq!(seen("ta"), ["scoped"]);
            assert_eq!(seen("tb"), ["global"]);
            assert_eq!(
                tools
                    .definitions()
                    .into_iter()
                    .map(|d| d.description)
                    .collect::<Vec<_>>(),
                ["global"]
            );
            host.agents().dispose_agent(&a).await.unwrap();
            assert_eq!(seen("ta"), ["global"], "the scoped tool outlived its agent");
            host.agents().dispose_agent(&b).await.unwrap();
        }

        /// Ask 46: the working-directory service follows a move: `set`
        /// records `workspace-root/change`, `get` reads it, a notice is queued
        /// for the next step; a missing directory is refused.
        #[tokio::test]
        async fn working_directory_follows_a_move() {
            use crate::plugin_host::registries::working_directory::WorkingDirectoryRead;
            let host = host();
            let sub = host._dir.path().join("sub");
            std::fs::create_dir(&sub).unwrap();
            let agent = host.create("wd").await.unwrap();
            let handle = agent.clone() as AgentRef;
            let service = crate::plugins::interim::WorkingDirectory;
            let moved = service.set(&handle, "sub", None).await.unwrap();
            assert_eq!(moved, sub.to_string_lossy());
            assert_eq!(WorkingDirectoryRead::get(&service, &*agent), moved);
            let events = AgentHandle::snapshot_events(&*agent, 0, None);
            assert!(events.iter().any(
                |e| e["type"] == "workspace-root/change" && e["data"]["cwd"] == moved.as_str()
            ));
            assert!(
                agent.session().inbox().unwrap().has_pending(),
                "no change notice was queued"
            );
            let missing = service.set(&handle, "nowhere", None).await.unwrap_err();
            assert_eq!(
                missing,
                "working-directory: directory does not exist: \"nowhere\""
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Ask 50: a command registered through an agent's context is listed
        /// and resolved for that agent only, shadowing a global one.
        #[tokio::test]
        async fn agent_scoped_commands_shadow_global_ones() {
            use crate::plugin_host::registries::commands::*;
            let host = host();
            host.ctx
                .plugin(
                    package("@deepseek-ai/dsh-commands"),
                    json!({}),
                    Scope::default(),
                )
                .unwrap();
            let commands = host.ctx.get::<Commands>("commands").unwrap();
            let definition = |description: &str| CommandDefinition {
                definition_id: None,
                name: "probe".into(),
                description: description.into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(|_| {
                    Box::pin(async {
                        Ok(CommandResult::Success {
                            text: None,
                            source_event_seq: None,
                        })
                    })
                }),
            };
            let a = host.create("ca").await.unwrap();
            let b = host.create("cb").await.unwrap();
            commands.register(&host.ctx, definition("global")).unwrap();
            commands
                .register(&a.context(), definition("scoped"))
                .unwrap();
            let seen = |agent: &Arc<Agent>| -> Vec<Value> {
                commands
                    .list_for(&(agent.clone() as AgentRef))
                    .iter()
                    .map(|d| d["description"].clone())
                    .collect()
            };
            assert_eq!(seen(&a), [json!("scoped")]);
            assert_eq!(seen(&b), [json!("global")]);
            assert_eq!(commands.list().len(), 1);
            assert_eq!(
                commands.find_for("probe", Some("ca")).unwrap().description,
                "scoped"
            );
            host.agents().dispose_agent(&a).await.unwrap();
            host.agents().dispose_agent(&b).await.unwrap();
        }

        /// spine3 blocker 3: a service disposes only its own agents.
        #[tokio::test]
        async fn disposal_refuses_another_services_agent() {
            let (one, other) = (host(), host());
            let agent = one.create("m1").await.unwrap();
            let refused = other.agents().dispose_agent(&agent).await;
            assert!(refused.unwrap_err().contains("another agents service"));
            assert!(one.agents().get("m1").is_some());
            assert!(!agent.disposing());
            one.agents().dispose_agent(&agent).await.unwrap();
            assert!(one.agents().get("m1").is_none());
        }

        /// spine3 blocker 2: an activity publishes `idle` before it ends, and
        /// a wake latched behind an aborted activity restarts the driver
        /// through both transitions (`idle`, then `running`).
        #[tokio::test]
        async fn latched_restart_publishes_both_transitions() {
            let host = host();
            let statuses = Arc::new(Mutex::new(Vec::<String>::new()));
            host.ctx
                .on::<AgentStatus>(Arc::new({
                    let statuses = statuses.clone();
                    move |_: &AgentRef, status: &str| {
                        statuses.lock().unwrap().push(status.to_owned());
                    }
                }))
                .unwrap();
            let (entered, mut entering) = watch::channel(0usize);
            let calls = Arc::new(AtomicUsize::new(0));
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let calls = calls.clone();
                    move |input: Arc<PreStep>, _next| {
                        let (calls, entered) = (calls.clone(), entered.clone());
                        Box::pin(async move {
                            let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
                            entered.send_replace(call);
                            if call == 1 {
                                let mut signal = input.signal.clone();
                                let _ = signal.wait_for(|fired| *fired).await;
                            }
                            Ok(PreStepDecision::Reject)
                        })
                    }
                }))
                .unwrap();
            let agent = host.create("r1").await.unwrap();
            agent.followup(reminder("first")).unwrap();
            let _ = entering.wait_for(|calls| *calls == 1).await;
            agent.cancel(CancelCause::User, true).unwrap();
            agent.followup(reminder("after abort")).unwrap();
            let _ = entering.wait_for(|calls| *calls == 2).await;
            agent.when_idle().await;
            assert_eq!(
                *statuses.lock().unwrap(),
                ["running", "idle", "running", "idle"]
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// The activity's cancellation as an `AbortSignal` (`phase.abort`):
        /// a tool call's `abort_signal` aborts inside `agent.cancel`, with
        /// the call's reason, as the original's synchronous `AbortSignal.any`
        /// chain does; another activity gets a fresh signal, and a signal
        /// that is not the activity's has none.
        #[tokio::test]
        async fn a_tool_calls_abort_signal_aborts_within_cancel() {
            use crate::plugin_host::registries::tools::ToolInvocation;
            use crate::plugins::shell::signal::AbortReason;
            let host = host();
            let slot: Arc<Mutex<Option<Arc<Agent>>>> = Arc::default();
            let earlier: Arc<Mutex<Option<crate::plugin_host::registries::Signal>>> = Arc::default();
            let seen = Arc::new(Mutex::new(Vec::<(bool, bool, bool, Option<AbortReason>)>::new()));
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let (slot, seen, earlier) = (slot.clone(), seen.clone(), earlier.clone());
                    move |input: Arc<PreStep>, _next| {
                        let (slot, seen, earlier) = (slot.clone(), seen.clone(), earlier.clone());
                        Box::pin(async move {
                            let agent = slot.lock().unwrap().clone().expect("agent");
                            let handle = agent.handle();
                            // Neither an unrelated signal nor an earlier
                            // activity's receiver follows this activity.
                            let tool_signal = agent.tool_signal();
                            let stale = earlier.lock().unwrap().replace(tool_signal.clone());
                            let unrelated = handle.activity_signal(&crate::plugin_host::registries::never()).is_none()
                                && handle.activity_signal(&input.signal).is_none()
                                && stale.is_none_or(|mut stale| {
                                    // Even after reading every value sent so far.
                                    stale.borrow_and_update();
                                    handle.activity_signal(&stale).is_none()
                                });
                            let call = ToolInvocation {
                                agent: handle,
                                turn: 1,
                                step: 1,
                                call_id: "c".into(),
                                name: "t".into(),
                                arguments: json!({}),
                                call_seq: 0,
                                signal: tool_signal,
                            };
                            let signal = call.abort_signal("tool call aborted");
                            let before = signal.aborted();
                            agent.cancel(CancelCause::User, true).unwrap();
                            seen.lock().unwrap().push((unrelated, before, signal.aborted(), signal.reason()));
                            Ok(PreStepDecision::Reject)
                        })
                    }
                }))
                .unwrap();
            let agent = host.create("as1").await.unwrap();
            *slot.lock().unwrap() = Some(agent.clone());
            for text in ["first", "second"] {
                agent.followup(reminder(text)).unwrap();
                agent.when_idle().await;
            }
            slot.lock().unwrap().take();
            let aborted = (true, false, true, Some(AbortReason::Other("tool call aborted".into())));
            assert_eq!(*seen.lock().unwrap(), [aborted.clone(), aborted]);
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Blocker 2: a panicking `agent/created` listener rolls back.
        #[tokio::test]
        async fn panicking_created_listener_rolls_back() {
            let host = host();
            let disposed = host.count_disposed();
            host.ctx
                .on::<AgentCreated>(Arc::new(|_agent: AgentRef| {
                    Box::pin(async { panic!("listener failure") })
                }))
                .unwrap();
            let error = host.create("t3").await.err().unwrap();
            assert!(error.contains("panicked"), "{error}");
            assert!(host.agents().get("t3").is_none());
            assert_eq!(disposed.load(Ordering::SeqCst), 1);
        }

        /// Blockers 3 and 4: a pre-step callback is awaited through its
        /// cancellation cleanup; cancel(keep_inbox) returns the claim
        /// without restarting the driver; the first cause wins.
        #[tokio::test]
        async fn kept_input_waits_for_a_wake() {
            let host = host();
            let calls = Arc::new(AtomicUsize::new(0));
            let cleaned = Arc::new(AtomicBool::new(false));
            let (entered, mut entering) = watch::channel(0usize);
            host.ctx
                .on::<AgentPreStep>(Arc::new({
                    let (calls, cleaned) = (calls.clone(), cleaned.clone());
                    move |input: Arc<PreStep>, _next| {
                        let (calls, cleaned, entered) =
                            (calls.clone(), cleaned.clone(), entered.clone());
                        Box::pin(async move {
                            let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
                            entered.send_replace(call);
                            if call == 1 {
                                let mut signal = input.signal.clone();
                                let _ = signal.wait_for(|fired| *fired).await;
                                tokio::time::sleep(Duration::from_millis(30)).await;
                                cleaned.store(true, Ordering::SeqCst);
                            }
                            Ok(PreStepDecision::Reject)
                        })
                    }
                }))
                .unwrap();
            let agent = host.create("t4").await.unwrap();
            agent.followup(reminder("queued")).unwrap();
            let _ = entering.wait_for(|calls| *calls == 1).await;
            agent
                .cancel(
                    CancelCause::Hook {
                        reason: "first".into(),
                    },
                    true,
                )
                .unwrap();
            agent.cancel(CancelCause::User, true).unwrap();
            assert_eq!(
                agent.cancel_cause(),
                Some(CancelCause::Hook {
                    reason: "first".into()
                })
            );
            agent.when_idle().await;
            assert!(
                cleaned.load(Ordering::SeqCst),
                "pre-step cleanup was dropped"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(
                calls.load(Ordering::SeqCst),
                1,
                "kept input restarted the driver"
            );
            assert_eq!(AgentHandle::status(&*agent), AgentStatusKind::Idle);
            assert!(agent.session().inbox().unwrap().has_pending());
            agent.wake();
            let _ = entering.wait_for(|calls| *calls == 2).await;
            agent.when_idle().await;
            host.agents().dispose_agent(&agent).await.unwrap();
            // Blocker 4: no driver starts once teardown began.
            agent.wake();
            assert_eq!(AgentHandle::status(&*agent), AgentStatusKind::Idle);
        }

        struct Scripted(Vec<Value>);
        impl crate::plugin_host::registries::llm::Adapter for Scripted {
            fn model_info(
                &self,
                _: &str,
                _: &str,
            ) -> Result<crate::plugin_host::registries::llm::ModelInfo, String> {
                Ok(Default::default())
            }
            fn stream(&self, _: GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
                Box::new(crate::plugin_host::registries::llm::Chunks(
                    self.0.clone().into(),
                ))
            }
        }

        /// Ask 26 (producer side): a turn publishes `agent/assistant-stream`
        /// frames in the original shape: start, one chunk per delivered chunk
        /// with the durable stream's time, and an end naming the committed
        /// `assistant/message` seq; revisions are dense from 1.
        #[tokio::test]
        async fn turn_publishes_assistant_stream_frames() {
            let host = host();
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let chunks = vec![
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": "hi"}),
                json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ];
            let _adapter = llm
                .register_adapter(
                    &host.ctx,
                    vec!["scripted".into()],
                    Arc::new(Scripted(chunks.clone())),
                )
                .unwrap();
            let frames = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
            host.ctx
                .on::<AgentAssistantStream>(Arc::new({
                    let frames = frames.clone();
                    move |agent: &AgentRef, frame: &Value| {
                        frames
                            .lock()
                            .unwrap()
                            .push((agent.id().to_owned(), frame.clone()));
                    }
                }))
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host
                .agents()
                .create("s1", &cwd, "scripted", "m")
                .await
                .unwrap();
            agent.followup(reminder("go")).unwrap();
            agent.when_idle().await;
            let frames = frames.lock().unwrap().clone();
            let message_seq = agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap())
                .find(|event| event["type"] == "assistant/message")
                .map(|event| event["seq"].clone())
                .expect("assistant/message committed");
            assert_eq!(frames.len(), 6, "{frames:?}");
            assert!(frames.iter().all(|(id, _)| id == "s1"));
            let frames: Vec<Value> = frames.into_iter().map(|(_, frame)| frame).collect();
            for (n, frame) in frames.iter().enumerate() {
                assert_eq!(frame["attemptId"], "s1:1");
                assert_eq!(frame["revision"], n as u64 + 1);
            }
            assert_eq!(frames[0]["type"], "start");
            assert_eq!(
                (frames[0]["turn"].clone(), frames[0]["step"].clone()),
                (json!(1), json!(1))
            );
            for (n, chunk) in chunks.iter().enumerate() {
                assert_eq!(frames[n + 1]["type"], "chunk");
                assert_eq!(frames[n + 1]["index"], n as u64);
                assert_eq!(&frames[n + 1]["chunk"], chunk);
                assert!(frames[n + 1]["time"].is_i64());
            }
            assert_eq!(
                frames[5],
                json!({"type": "end", "attemptId": "s1:1", "revision": 6, "index": 4,
                    "outcome": {"kind": "committed", "eventType": "assistant/message", "seq": message_seq}})
            );
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Blocker 5: a notice keeps the observers selected when its row was
        /// read: an observer removed by an earlier observer of the same
        /// notice still hears it, and not later ones. Blocker 7 (ask 43): a
        /// same-thread inbox mutation from an observer is refused. (Single
        /// runtime thread, thread policy: no cross-thread append.)
        #[tokio::test]
        async fn notices_survive_listener_removal_mid_delivery() {
            let host = host();
            let agent = host.create("t5").await.unwrap();
            let heard = Arc::new(Mutex::new(Vec::<u64>::new()));
            let reentry = Arc::new(Mutex::new(Vec::<bool>::new()));
            let removal: Arc<Mutex<Option<crate::plugin_host::Effect>>> = Arc::default();
            host.ctx
                .on::<SessionEvent>(Arc::new({
                    let (reentry, removal) = (reentry.clone(), removal.clone());
                    move |agent: &AgentRef, event: &Value| {
                        if event["type"] != "agent/inbox/spliced" {
                            return;
                        }
                        if let Some(effect) = removal.lock().unwrap().take() {
                            reentry
                                .lock()
                                .unwrap()
                                .push(agent.inject(reminder("nested")).is_err());
                            effect.dispose();
                        }
                    }
                }))
                .unwrap();
            let later = host
                .ctx
                .on::<SessionEvent>(Arc::new({
                    let heard = heard.clone();
                    move |_: &AgentRef, event: &Value| {
                        if event["type"] == "agent/inbox/spliced" {
                            heard.lock().unwrap().push(event["seq"].as_u64().unwrap());
                        }
                    }
                }))
                .unwrap();
            *removal.lock().unwrap() = Some(later);
            AgentHandle::inject(&*agent, reminder("first")).unwrap();
            AgentHandle::inject(&*agent, reminder("second")).unwrap();
            assert_eq!(
                heard.lock().unwrap().len(),
                1,
                "the removed observer lost its selected notice or heard a later one"
            );
            assert_eq!(*reentry.lock().unwrap(), vec![true]);
            host.agents().dispose_agent(&agent).await.unwrap();
        }

        /// Blocker 5: both splices of a claim publish before either claim.
        #[tokio::test]
        async fn claim_splices_publish_before_claims() {
            use crate::session_files::{Encoding, SessionStore, CURRENT};
            let root = tempfile::tempdir().unwrap();
            let sessions =
                crate::sqlite_sessions::LiveSqliteSessions::new(Arc::new(SessionStore {
                    root: root.path().join("sessions"),
                    encoding: Encoding::Plain,
                    cache: None,
                }));
            let header = Header {
                version: CURRENT,
                stored_version: CURRENT,
                id: WireText::from("claims"),
                created_at: 1,
                cwd: Some(root.path().to_string_lossy().as_ref().into()),
                parent: None,
                seeded: false,
                origin: None,
                delegation_depth: 0,
                agent_preset: None,
            };
            let session = sessions.create(&header, None).unwrap().unwrap();
            let message =
                |text: &str| InboxMessage::schedule_reminder(&WireText::from(text)).unwrap();
            session
                .append_inbox(InboxTarget::NextTurn, message("turn"))
                .unwrap();
            session
                .append_inbox(InboxTarget::NextStep, message("step"))
                .unwrap();
            session.open_turn().unwrap();
            session.claim_inbox(InboxTarget::NextTurn).unwrap();
            let mut observed = Observed::default();
            for text in session.logical_events().unwrap() {
                let event: Value = serde_json::from_str(&text).unwrap();
                if event["type"] != "session" {
                    observed.fold(&Arc::new(event));
                }
            }
            observed.release_claims();
            let claim = observed.pending.len() - 4;
            observed.pending.drain(..claim);
            let kinds: Vec<&str> = observed
                .pending
                .iter()
                .map(|notice| match notice {
                    Notice::Event(_) => "event",
                    Notice::Claimed(..) => "claimed",
                    Notice::Inserted(_) => "inserted",
                    Notice::Discarded(_) => "discarded",
                })
                .collect();
            assert_eq!(kinds, ["event", "event", "claimed", "claimed"]);
            sessions.dispose(&session).await.unwrap();
            sessions.close().await.unwrap();
        }
    }
}
