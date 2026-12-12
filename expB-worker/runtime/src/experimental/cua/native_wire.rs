//! The JSONL wire of `NativeClient` (`src/native-client.ts`): one Agent's
//! ordered connection to the native helper.
//!
//! [`NativeWire`] is the sans-IO core (request framing and limits, reply and
//! diagnostic parsing, the single active request, failure latching and the
//! bounded screenshot diagnostic buffer). [`NativeConnection`] drives it over
//! any byte stream pair with the original's deadlines: the operation timeout
//! sends `{"type":"cancel","id"}` and waits `graceMs` for the helper to
//! acknowledge before the connection is declared failed.

use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::coordinates::js_number;
use super::native_error::NativeError;

const SCREENSHOT_PREFIX: &str = "[cua-screenshot] ";
const DIAGNOSTIC_BUFFER_BYTES: usize = 8192;

/// Request or Host-only cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestKind {
    Request,
    Cleanup,
}

/// Outcome of the active request, produced by [`NativeWire::receive`] or [`NativeWire::fail`].
#[derive(Clone, Debug, PartialEq)]
pub enum WireOutcome {
    Resolved { id: String, result: Value },
    Rejected { id: String, error: NativeError },
}

impl WireOutcome {
    /// The request this outcome settles.
    pub fn id(&self) -> &str {
        match self {
            WireOutcome::Resolved { id, .. } | WireOutcome::Rejected { id, .. } => id,
        }
    }
}

#[derive(Debug)]
struct Active {
    kind: RequestKind,
    id: String,
}

/// Sans-IO state of one native connection.
#[derive(Debug)]
pub struct NativeWire {
    max_request_bytes: usize,
    max_response_bytes: usize,
    buffered: Vec<u8>,
    failure: Option<NativeError>,
    active: Option<Active>,
    diagnostics: VecDeque<String>,
    diagnostic_bytes: usize,
    discarded_diagnostics: bool,
}

impl NativeWire {
    pub fn new(max_request_bytes: usize, max_response_bytes: usize) -> Self {
        Self {
            max_request_bytes,
            max_response_bytes,
            buffered: Vec::new(),
            failure: None,
            active: None,
            diagnostics: VecDeque::new(),
            diagnostic_bytes: 0,
            discarded_diagnostics: false,
        }
    }

    pub fn failure(&self) -> Option<&NativeError> {
        self.failure.as_ref()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active.as_ref().map(|a| a.id.as_str())
    }

    /// The kind of the operation awaiting its reply.
    pub fn active_kind(&self) -> Option<RequestKind> {
        self.active.as_ref().map(|a| a.kind)
    }

    /// Start one operation and return its frame (`send` up to the write).
    ///
    /// # Errors
    /// The latched failure, `NATIVE_BUSY`, or `NATIVE_REQUEST_LIMIT` (which
    /// fails the connection for a cleanup).
    pub fn begin(
        &mut self,
        kind: RequestKind,
        id: &str,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Vec<u8>, NativeError> {
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        if self.active.is_some() {
            return Err(NativeError::new(
                "NATIVE_BUSY",
                "Await native operations sequentially",
            ));
        }
        self.diagnostics.clear();
        self.diagnostic_bytes = 0;
        self.discarded_diagnostics = false;
        let mut frame = serde_json::to_vec(&json!({"id": id, "method": method, "params": params}))
            .expect("JSON values serialize");
        frame.push(b'\n');
        if frame.len() > self.max_request_bytes {
            let error = NativeError::new(
                "NATIVE_REQUEST_LIMIT",
                "Request exceeded the configured byte limit before dispatch",
            );
            if kind == RequestKind::Cleanup {
                self.fail(error.clone());
            }
            return Err(error);
        }
        self.active = Some(Active {
            kind,
            id: id.to_owned(),
        });
        Ok(frame)
    }

    /// The cancellation frame for the active request.
    pub fn cancel_frame(id: &str) -> Vec<u8> {
        let mut frame = serde_json::to_vec(&json!({"type": "cancel", "id": id})).expect("JSON");
        frame.push(b'\n');
        frame
    }

    /// Latch a failure; rejects the active operation with it.
    pub fn fail(&mut self, error: NativeError) -> Option<WireOutcome> {
        if self.failure.is_some() {
            return None;
        }
        self.failure = Some(error.clone());
        self.buffered.clear();
        self.active.take().map(|active| WireOutcome::Rejected {
            id: active.id,
            error,
        })
    }

    /// Feed received bytes; returns settled operations in order.
    pub fn receive(&mut self, chunk: &[u8]) -> Vec<WireOutcome> {
        let mut outcomes = Vec::new();
        let mut offset = 0;
        while offset < chunk.len() && self.failure.is_none() {
            let newline = chunk[offset..]
                .iter()
                .position(|&b| b == b'\n')
                .map(|i| offset + i);
            let end = newline.map_or(chunk.len(), |n| n + 1);
            let piece = &chunk[offset..end];
            if self.buffered.len() + piece.len() > self.max_response_bytes {
                outcomes.extend(self.fail(NativeError::new(
                    "NATIVE_RESPONSE_LIMIT",
                    "Helper response exceeded the configured byte limit",
                )));
                return outcomes;
            }
            self.buffered.extend_from_slice(piece);
            if newline.is_some() {
                outcomes.extend(self.receive_frame());
            }
            offset = end;
        }
        outcomes
    }

    fn receive_frame(&mut self) -> Vec<WireOutcome> {
        let frame = std::mem::take(&mut self.buffered);
        match self.parse_frame(&frame[..frame.len() - 1]) {
            Ok(outcomes) => outcomes,
            Err(()) => self
                .fail(NativeError::new(
                    "NATIVE_PROTOCOL",
                    "Helper returned an invalid response; acquire fresh application handles",
                ))
                .into_iter()
                .collect(),
        }
    }

    fn parse_frame(&mut self, line: &[u8]) -> Result<Vec<WireOutcome>, ()> {
        let text = std::str::from_utf8(line).map_err(|_| ())?;
        let value: Value = serde_json::from_str(text).map_err(|_| ())?;
        let object = value.as_object().ok_or(())?;
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        let id = object.get("id").and_then(Value::as_str);
        let reply = match (id, keys.len()) {
            (Some(id), 2) if object.contains_key("result") => {
                Some((id, Ok(object["result"].clone())))
            }
            (Some(id), 2) if object.contains_key("error") => {
                let error = object["error"].as_object().ok_or(())?;
                let code = error
                    .get("code")
                    .and_then(Value::as_str)
                    .filter(|c| !c.is_empty());
                let message = error.get("message").and_then(Value::as_str);
                match (code, message, error.len()) {
                    (Some(code), Some(message), 2) => {
                        Some((id, Err(NativeError::new(code, message))))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((id, reply)) = reply else {
            self.retain_diagnostic(object)?;
            return Ok(Vec::new());
        };
        let active = match self.active.take() {
            Some(active) if active.id == id => active,
            other => {
                self.active = other;
                return Err(());
            }
        };
        Ok(match reply {
            Ok(result) => vec![WireOutcome::Resolved {
                id: active.id,
                result,
            }],
            Err(error) => {
                if active.kind == RequestKind::Cleanup || error.code == "NATIVE_RESPONSE_LIMIT" {
                    self.fail(error.clone());
                }
                vec![WireOutcome::Rejected {
                    id: active.id,
                    error,
                }]
            }
        })
    }

    /// Diagnostic frames: `{type:'diagnostic', requestId, stage, elapsedMs, errorCode?}`.
    fn retain_diagnostic(&mut self, object: &Map<String, Value>) -> Result<(), ()> {
        if object.get("type").and_then(Value::as_str) != Some("diagnostic") {
            return Err(());
        }
        let request_id = object.get("requestId").and_then(Value::as_str).ok_or(())?;
        let stage = object.get("stage").and_then(Value::as_str).ok_or(())?;
        let elapsed = object
            .get("elapsedMs")
            .and_then(Value::as_f64)
            .filter(|e| *e >= 0.0)
            .ok_or(())?;
        let error_code = match object.get("errorCode") {
            None => None,
            Some(Value::String(code)) => Some(code.as_str()),
            Some(_) => return Err(()),
        };
        if Some(request_id) != self.active_id() {
            return Ok(());
        }
        let mut record = Map::new();
        record.insert("requestId".into(), request_id.into());
        record.insert("stage".into(), stage.into());
        record.insert("elapsedMs".into(), js_number(elapsed));
        if let Some(code) = error_code {
            record.insert("errorCode".into(), code.into());
        }
        let line = format!("{SCREENSHOT_PREFIX}{}", Value::Object(record));
        self.diagnostic_bytes += line.len();
        self.diagnostics.push_back(line);
        while self.diagnostic_bytes > DIAGNOSTIC_BUFFER_BYTES {
            let discarded = self
                .diagnostics
                .pop_front()
                .expect("bytes belong to retained records");
            self.diagnostic_bytes -= discarded.len();
            self.discarded_diagnostics = true;
        }
        Ok(())
    }

    /// The retained screenshot diagnostics of the current request.
    pub fn screenshot_diagnostics(&self) -> String {
        let mut records: Vec<&str> = self.diagnostics.iter().map(String::as_str).collect();
        if self.discarded_diagnostics {
            records.insert(0, "[Earlier screenshot diagnostic records were discarded from the bounded diagnostic buffer.]");
        }
        records.join("\n")
    }
}

/// Deadlines of one connection (`NativeClientConfig`).
#[derive(Clone, Copy, Debug)]
pub struct NativeDeadlines {
    pub timeout: Duration,
    pub screenshot_timeout: Duration,
    pub grace: Duration,
}

/// An abort listener: posts the interruption to the connection's event loop.
type Listener = Box<dyn FnOnce() + Send>;

/// Caller cancellation (`AbortSignal`) for [`NativeConnection::request`].
#[derive(Clone, Default)]
pub struct CancelToken {
    inner: Arc<TokenInner>,
}

#[derive(Default)]
struct TokenInner {
    cancelled: AtomicBool,
    /// Abort listeners by registration key (`addEventListener('abort', …, {once})`).
    wakers: Mutex<(u64, Vec<(u64, Listener)>)>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::SeqCst)
    }

    /// Cancel and run every registered listener once (outside the token's lock).
    pub fn cancel(&self) {
        self.inner.cancelled.store(true, Ordering::SeqCst);
        let listeners = std::mem::take(&mut self.lock().1);
        for (_, listener) in listeners {
            listener();
        }
    }

    fn lock(&self) -> MutexGuard<'_, (u64, Vec<(u64, Listener)>)> {
        self.inner
            .wakers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Register a listener. If the token was cancelled concurrently and the listener was
    /// not taken by that cancellation, it runs now.
    fn listen(&self, listener: Listener) -> u64 {
        let key = {
            let mut wakers = self.lock();
            wakers.0 += 1;
            let key = wakers.0;
            wakers.1.push((key, listener));
            key
        };
        if self.is_cancelled() {
            if let Some(listener) = self.take(key) {
                listener();
            }
        }
        key
    }

    fn take(&self, key: u64) -> Option<Listener> {
        let mut wakers = self.lock();
        let index = wakers
            .1
            .iter()
            .position(|(registered, _)| *registered == key)?;
        Some(wakers.1.remove(index).1)
    }
}

/// Frames for the writer thread, tagged with the failure they report.
enum Outgoing {
    Request(Vec<u8>),
    Cancel(Vec<u8>),
}

/// Waits until the transport has closed (`handle.waitForClose()`): `Err` when the peer
/// did not settle cleanly (for the Windows pipe, `NATIVE_CLEANUP`).
pub type WaitForClose = Box<dyn FnOnce() -> Result<(), NativeError> + Send>;

/// A resource cleanup: `can_request` is false after a forced closure. It returns its first
/// step without blocking, as the pin's async callback runs to its first `await`.
pub type CleanupFn = dyn Fn(bool) -> CleanupStep + Send + Sync;

/// One step of a cleanup callback, the synchronous stretch of an async function up to an
/// `await`. Disposal runs every callback's steps on the connection's event loop in the
/// pin's microtask order.
pub enum CleanupStep {
    /// The callback settled.
    Done(Result<(), NativeError>),
    /// `await` of an already settled promise (`Promise.resolve().then(…)`): continue after
    /// every microtask that was queued before.
    Then(Box<dyn FnOnce() -> CleanupStep + Send>),
    /// `await` of a native request or other settlement: continue with its outcome once it
    /// settles.
    Await(
        PendingCleanup,
        Box<dyn FnOnce(Result<Value, NativeError>) -> CleanupStep + Send>,
    ),
}

impl CleanupStep {
    /// Run the remaining steps on this thread (outside disposal, nothing else interleaves).
    ///
    /// # Errors
    /// The callback's failure.
    pub fn drive(self) -> Result<(), NativeError> {
        let mut step = self;
        loop {
            step = match step {
                Self::Done(outcome) => return outcome,
                Self::Then(next) => next(),
                Self::Await(pending, next) => next(pending.wait()),
            };
        }
    }
}

type Outcome = Result<Value, NativeError>;
/// A reaction to a settlement; it only schedules work.
type Reaction = Box<dyn FnOnce(Outcome) + Send>;
/// Work on the event loop: a microtask, a timer callback, or an event.
type Task = Box<dyn FnOnce(&Arc<Shared>) + Send>;

/// The event loop a promise belongs to: settlements made on other threads are posted to
/// it as events.
#[derive(Clone)]
struct Home {
    id: usize,
    events: mpsc::Sender<Event>,
}

thread_local! {
    /// The event loop running on this thread, if any.
    static CURRENT: std::cell::RefCell<Option<Home>> = const { std::cell::RefCell::new(None) };
}

fn current_home() -> Option<Home> {
    CURRENT.with(|current| current.borrow().clone())
}

fn on_loop(id: usize) -> bool {
    CURRENT.with(|current| current.borrow().as_ref().is_some_and(|home| home.id == id))
}

enum CellState {
    Pending(Vec<Reaction>),
    Settled(Outcome),
}

/// A promise: settled once; observed by reactions (awaits on an event loop) or by a
/// blocking wait.
struct Cell {
    state: Mutex<CellState>,
    settled: Condvar,
    /// The event loop this promise was created on.
    home: Option<Home>,
}

impl Cell {
    /// A promise of the event loop running on this thread, if any.
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(CellState::Pending(Vec::new())),
            settled: Condvar::new(),
            home: current_home(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, CellState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Settle once. A promise of an event loop, settled on another thread, settles when
    /// the loop takes the posted event (an I/O event of the pin).
    fn settle(self: &Arc<Self>, outcome: Outcome) {
        if let Some(home) = &self.home {
            if !on_loop(home.id) {
                match home.events.send(Event::Settle(Arc::clone(self), outcome)) {
                    Ok(()) => return,
                    Err(mpsc::SendError(Event::Settle(_, outcome))) => {
                        self.settle_now(outcome);
                        return;
                    }
                    Err(_) => return,
                }
            }
        }
        self.settle_now(outcome);
    }

    fn settle_now(&self, outcome: Outcome) {
        let mut state = self.lock();
        let reactions = match &mut *state {
            CellState::Settled(_) => return,
            CellState::Pending(reactions) => std::mem::take(reactions),
        };
        *state = CellState::Settled(outcome.clone());
        drop(state);
        self.settled.notify_all();
        for reaction in reactions {
            reaction(outcome.clone());
        }
    }

    /// React to the settlement: now when already settled, else when it settles.
    fn react(&self, reaction: Reaction) {
        let mut state = self.lock();
        match &mut *state {
            CellState::Pending(reactions) => reactions.push(reaction),
            CellState::Settled(outcome) => {
                let outcome = outcome.clone();
                drop(state);
                reaction(outcome);
            }
        }
    }

    fn wait(&self) -> Outcome {
        let mut state = self.lock();
        loop {
            if let CellState::Settled(outcome) = &*state {
                return outcome.clone();
            }
            state = self
                .settled
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// A settlement in flight (a promise): a begun cleanup request, a [`settlement`]
/// resolved by other code, or any blocking wait. It settles whether or not it is
/// observed; dropping it only discards the outcome.
pub struct PendingCleanup(Arc<Cell>);

impl PendingCleanup {
    /// Run a blocking wait on its own thread and settle with its outcome. Created in a
    /// cleanup step, its settlement is an event of the connection's loop.
    pub fn from_wait(wait: impl FnOnce() -> Outcome + Send + 'static) -> Self {
        let cell = Cell::new();
        let settling = Arc::clone(&cell);
        std::thread::spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(wait))
                .unwrap_or_else(|_| {
                    Err(NativeError::new("NATIVE_CLEANUP", "Cleanup wait panicked"))
                });
            settling.settle(outcome);
        });
        Self(cell)
    }

    /// Block until it settles. Never call it on a connection's event loop (in a cleanup
    /// step): return [`CleanupStep::Await`] instead.
    ///
    /// # Errors
    /// Its failure.
    pub fn wait(self) -> Outcome {
        self.0.wait()
    }
}

/// Resolves the [`PendingCleanup`] of a [`settlement`] (the pin's promise resolvers).
pub struct Settle(Arc<Cell>);

impl Settle {
    /// Settle it. On its event loop this queues the awaiting continuation as a microtask;
    /// elsewhere the settlement is an event.
    pub fn settle(self, outcome: Outcome) {
        self.0.settle(outcome);
    }
}

/// `Promise.withResolvers()` for cleanup steps.
pub fn settlement() -> (Settle, PendingCleanup) {
    let cell = Cell::new();
    (Settle(Arc::clone(&cell)), PendingCleanup(cell))
}

/// `combineFailures`: one failure, or an `AggregateError` naming both. Rust errors are
/// values, so the pin's identity checks are approximated by equality, and "an aggregate
/// includes the other" by the aggregate's rendered text containing the other error.
pub(crate) fn combine_failures(original: NativeError, cleanup: NativeError) -> NativeError {
    if original == cleanup {
        return original;
    }
    let includes = |aggregate: &NativeError, error: &NativeError| {
        aggregate.code == "AggregateError" && aggregate.message.contains(&error.to_string())
    };
    if includes(&original, &cleanup) {
        return original;
    }
    if includes(&cleanup, &original) {
        return cleanup;
    }
    NativeError {
        code: "AggregateError".into(),
        message: format!(
            "Native operation and cleanup failed.\nOperation: {original}\nCleanup: {cleanup}"
        ),
    }
}

/// An event for the connection's loop.
enum Event {
    /// A macrotask: an I/O callback, a caller's command, an abort.
    Run(Task),
    /// A settlement made on another thread.
    Settle(Arc<Cell>, Outcome),
    /// The connection was dropped.
    Stop,
}

/// The active request (`this.active`).
struct ActiveOp {
    op: u64,
    kind: RequestKind,
    outcome: Arc<Cell>,
}

/// One `send` invocation's local state.
struct Op {
    id: String,
    interruption: Option<NativeError>,
    timer: u64,
    cancellation: Option<u64>,
    listener: Option<(CancelToken, u64)>,
    capture: bool,
}

struct Timer {
    at: Instant,
    key: u64,
    task: Task,
}

/// The client's state, owned by its event loop: only the loop thread locks it, and
/// never while running a cleanup callback.
struct LoopState {
    wire: NativeWire,
    active: Option<ActiveOp>,
    ops: HashMap<u64, Op>,
    next_op: u64,
    /// `this.disposal`, `this.transportClosed`.
    disposal: Option<Arc<Cell>>,
    transport: Option<Arc<Cell>>,
    wait_for_close: Option<WaitForClose>,
    closer: Option<Box<dyn FnOnce() + Send>>,
    outgoing: Option<mpsc::SyncSender<Outgoing>>,
    cleanups: Vec<(u64, Arc<CleanupFn>)>,
    next_cleanup: u64,
    timers: Vec<Timer>,
    next_timer: u64,
    stopping: bool,
    /// Callouts (the transport closer) run once the lock is released.
    deferred: Vec<Box<dyn FnOnce() + Send>>,
}

impl LoopState {
    fn disposed(&self) -> bool {
        self.wire.failure().is_some() || self.disposal.is_some()
    }

    /// `fail`: latch the first failure, reject the active request, close the transport.
    fn fail(&mut self, error: NativeError) {
        if self.wire.failure().is_some() {
            return;
        }
        if let Some(WireOutcome::Rejected { error, .. }) = self.wire.fail(error) {
            if let Some(active) = self.active.take() {
                active.outcome.settle(Err(error));
            }
        }
        self.latched();
    }

    /// The side effects of a failure the wire latched: reject the active request and
    /// close the transport (after the lock is released).
    fn latched(&mut self) {
        if let (Some(active), Some(failure)) = (self.active.take(), self.wire.failure()) {
            active.outcome.settle(Err(failure.clone()));
        }
        if let Some(close) = self.closer.take() {
            self.deferred.push(close);
        }
    }

    fn add_timer(&mut self, after: Duration, task: Task) -> u64 {
        self.next_timer += 1;
        self.timers.push(Timer {
            at: Instant::now() + after,
            key: self.next_timer,
            task,
        });
        self.next_timer
    }

    fn clear_timer(&mut self, key: u64) {
        self.timers.retain(|timer| timer.key != key);
    }

    /// The earliest timer: its deadline and key.
    fn next_due(&self) -> Option<(Instant, u64)> {
        self.timers.iter().map(|timer| (timer.at, timer.key)).min()
    }

    fn take_timer(&mut self, key: u64) -> Option<Task> {
        let index = self.timers.iter().position(|timer| timer.key == key)?;
        Some(self.timers.remove(index).task)
    }
}

/// Frames queued for the writer thread and frames it has written.
#[derive(Default)]
struct WriteProgress {
    queued: u64,
    written: u64,
    failed: bool,
}

struct Shared {
    events: mpsc::Sender<Event>,
    state: Mutex<LoopState>,
    /// The microtask queue (loop thread only).
    micro: Mutex<VecDeque<Task>>,
    /// Awaits and helper threads whose settlement the loop still expects.
    pending: AtomicUsize,
    progress: Mutex<WriteProgress>,
    written: Condvar,
    deadlines: NativeDeadlines,
}

fn cancelled_error() -> NativeError {
    NativeError::new(
        "NATIVE_CANCELLED",
        "Operation cancelled; inspect fresh state before retrying input",
    )
}

fn closed_error() -> NativeError {
    NativeError::new(
        "NATIVE_CLOSED",
        "Helper is closed; acquire fresh application handles",
    )
}

fn disposed_error() -> NativeError {
    NativeError::new("NATIVE_DISPOSED", "Helper disposed")
}

impl Shared {
    fn id(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }

    /// Run `f` on the locked state; callouts it deferred run after the lock is released.
    fn with<R>(&self, f: impl FnOnce(&mut LoopState) -> R) -> R {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = f(&mut state);
        let deferred = std::mem::take(&mut state.deferred);
        drop(state);
        for callout in deferred {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(callout));
        }
        result
    }

    /// Queue a microtask (on the loop) or post the task as an event (elsewhere).
    fn schedule(&self, task: Task) {
        if on_loop(self.id()) {
            self.micro
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push_back(task);
        } else {
            let _ = self.events.send(Event::Run(task));
        }
    }

    /// `await cell`: run `next` as a microtask once the cell settles (at once when it has
    /// already settled). A settlement made on another thread arrives as an event.
    fn then(
        self: &Arc<Self>,
        cell: &Arc<Cell>,
        next: impl FnOnce(&Arc<Shared>, Outcome) + Send + 'static,
    ) {
        self.pending.fetch_add(1, Ordering::SeqCst);
        let shared = Arc::downgrade(self);
        cell.react(Box::new(move |outcome| {
            if let Some(shared) = shared.upgrade() {
                shared.schedule(Box::new(move |shared| {
                    shared.pending.fetch_sub(1, Ordering::SeqCst);
                    next(shared, outcome);
                }));
            }
        }));
    }

    /// Settle `result` with `promise`'s outcome two turns after it settles (an async
    /// function returning a promise).
    fn adopt(self: &Arc<Self>, promise: &Arc<Cell>, result: Arc<Cell>) {
        self.then(promise, move |shared, outcome| {
            shared.schedule(Box::new(move |_| result.settle(outcome)));
        });
    }

    /// Run `f` on the loop and return its result: directly on the loop thread, else as
    /// an event (`None` once the loop has stopped).
    fn call<R: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce(&Arc<Shared>) -> R + Send + 'static,
    ) -> Option<R> {
        if on_loop(self.id()) {
            return Some(f(self));
        }
        let (reply, replied) = mpsc::channel();
        self.events
            .send(Event::Run(Box::new(move |shared| {
                let _ = reply.send(f(shared));
            })))
            .ok()?;
        replied.recv().ok()
    }

    fn enqueue(&self, state: &mut LoopState, frame: Outgoing) {
        let message = match frame {
            Outgoing::Request(_) => "Writing a helper request failed",
            Outgoing::Cancel(_) => "Sending native cancellation failed",
        };
        let queued = state
            .outgoing
            .as_ref()
            .is_some_and(|outgoing| outgoing.try_send(frame).is_ok());
        if queued {
            self.progress
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .queued += 1;
        } else {
            state.fail(NativeError::new("NATIVE_IO", message));
        }
    }

    /// `interrupt` of one `send`: a cleanup fails the connection; a request records the
    /// interruption, arms the cancellation grace and writes the cancel frame once.
    fn interrupt(&self, state: &mut LoopState, op: u64, error: NativeError) {
        let Some(active) = &state.active else {
            return;
        };
        if active.op != op {
            return;
        }
        let kind = active.kind;
        let Some(local) = state.ops.get(&op) else {
            return;
        };
        if local.interruption.is_some() {
            return;
        }
        if kind == RequestKind::Cleanup {
            state.fail(error);
            return;
        }
        let id = local.id.clone();
        let cancellation = state.add_timer(
            self.deadlines.grace,
            Box::new(|shared| {
                shared.with(|state| {
                    state.fail(NativeError::new(
                        "NATIVE_CLEANUP",
                        "Native operation did not acknowledge cancellation; acquire fresh application handles",
                    ));
                });
            }),
        );
        let local = state.ops.get_mut(&op).expect("checked above");
        local.interruption = Some(error);
        local.cancellation = Some(cancellation);
        self.enqueue(state, Outgoing::Cancel(NativeWire::cancel_frame(&id)));
    }

    /// The reader's `data` event.
    fn receive(&self, bytes: &[u8]) {
        self.with(|state| {
            let failed = state.wire.failure().is_some();
            for outcome in state.wire.receive(bytes) {
                if let Some(active) = state.active.take() {
                    active.outcome.settle(match outcome {
                        WireOutcome::Resolved { result, .. } => Ok(result),
                        WireOutcome::Rejected { error, .. } => Err(error),
                    });
                }
            }
            if !failed && state.wire.failure().is_some() {
                state.latched();
            }
        });
    }

    /// `send`: admit one operation now (its synchronous part) and settle the returned
    /// promise when it completes.
    fn send(
        self: &Arc<Self>,
        kind: RequestKind,
        method: &str,
        params: &Map<String, Value>,
        signal: Option<CancelToken>,
        call_id: Option<String>,
    ) -> Arc<Cell> {
        let result = Cell::new();
        let started = self.with(|state| {
            let id = call_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            let failed = state.wire.failure().is_some();
            let frame = match state.wire.begin(kind, &id, method, params) {
                Ok(frame) => frame,
                Err(error) => {
                    if !failed && state.wire.failure().is_some() {
                        state.latched();
                    }
                    return Err(error);
                }
            };
            state.next_op += 1;
            let op = state.next_op;
            let outcome = Cell::new();
            state.active = Some(ActiveOp {
                op,
                kind,
                outcome: Arc::clone(&outcome),
            });
            let listener = signal.map(|signal| {
                let shared = Arc::downgrade(self);
                let key = signal.listen(Box::new(move || {
                    if let Some(shared) = shared.upgrade() {
                        let _ = shared.events.send(Event::Run(Box::new(move |shared| {
                            shared.with(|state| shared.interrupt(state, op, cancelled_error()));
                        })));
                    }
                }));
                (signal, key)
            });
            let capture = method == "screenshot";
            let timeout = if capture {
                self.deadlines
                    .timeout
                    .min(self.deadlines.screenshot_timeout)
            } else {
                self.deadlines.timeout
            };
            let timer = state.add_timer(
                timeout,
                Box::new(move |shared| {
                    let error = NativeError::new(
                        "NATIVE_TIMEOUT",
                        &format!("Operation exceeded {}ms", timeout.as_millis()),
                    );
                    shared.with(|state| shared.interrupt(state, op, error));
                }),
            );
            state.ops.insert(
                op,
                Op {
                    id,
                    interruption: None,
                    timer,
                    cancellation: None,
                    listener,
                    capture,
                },
            );
            self.enqueue(state, Outgoing::Request(frame));
            Ok((op, outcome))
        });
        match started {
            Err(error) => result.settle(Err(error)),
            Ok((op, outcome)) => {
                let settled = Arc::clone(&result);
                self.then(&outcome, move |shared, outcome| {
                    shared.complete(op, kind, outcome, settled);
                });
            }
        }
        result
    }

    /// The rest of `send` after `await outcome.promise`: its `finally` and `catch`.
    fn complete(self: &Arc<Self>, op: u64, kind: RequestKind, outcome: Outcome, result: Arc<Cell>) {
        let (interruption, diagnostics, failure) = self.with(|state| {
            let local = state.ops.remove(&op).expect("an admitted operation");
            state.clear_timer(local.timer);
            if let Some(cancellation) = local.cancellation {
                state.clear_timer(cancellation);
            }
            if let Some((signal, key)) = &local.listener {
                drop(signal.take(*key));
            }
            let diagnostics = if local.capture {
                state.wire.screenshot_diagnostics()
            } else {
                String::new()
            };
            (
                local.interruption,
                diagnostics,
                state.wire.failure().cloned(),
            )
        });
        // `const result = await …; this.throwIfFailed(); if (interruption) throw interruption`
        let error = match outcome {
            Ok(value) => match (&failure, &interruption) {
                (Some(failure), _) => failure.clone(),
                (None, Some(interruption)) => interruption.clone(),
                (None, None) => {
                    result.settle(Ok(value));
                    return;
                }
            },
            Err(error) => error,
        };
        let mut failure = match (interruption, failure) {
            (Some(interruption), None) => interruption,
            _ => error,
        };
        if !diagnostics.is_empty() {
            failure
                .message
                .push_str(&format!("\nScreenshot diagnostics:\n{diagnostics}"));
        }
        if kind == RequestKind::Cleanup {
            self.with(|state| state.fail(failure.clone()));
            let closed = self.wait_for_transport_close();
            let rejected = self.reject_after_cleanup(failure, &closed);
            self.then(&rejected, move |_, outcome| result.settle(outcome));
            return;
        }
        if self.with(|state| state.disposed()) {
            let disposal = self.dispose_promise();
            let rejected = self.reject_after_cleanup(failure, &disposal);
            self.then(&rejected, move |_, outcome| result.settle(outcome));
            return;
        }
        result.settle(Err(failure));
    }

    /// `rejectAfterCleanup`: await `cleanup`, then reject with the operation's failure
    /// (combined with the cleanup's).
    fn reject_after_cleanup(
        self: &Arc<Self>,
        original: NativeError,
        cleanup: &Arc<Cell>,
    ) -> Arc<Cell> {
        let result = Cell::new();
        let rejected = Arc::clone(&result);
        self.then(cleanup, move |_, outcome| {
            rejected.settle(Err(match outcome {
                Ok(_) => original,
                Err(error) => combine_failures(original, error),
            }));
        });
        result
    }

    /// `waitForTransportClose`: await the channel's closure once (on its own thread),
    /// then destroy the streams; later callers share the outcome.
    fn wait_for_transport_close(self: &Arc<Self>) -> Arc<Cell> {
        let (cell, wait) = self.with(|state| match &state.transport {
            Some(cell) => (Arc::clone(cell), None),
            None => {
                let cell = Cell::new();
                state.transport = Some(Arc::clone(&cell));
                (cell, state.wait_for_close.take())
            }
        });
        if let Some(wait) = wait {
            self.pending.fetch_add(1, Ordering::SeqCst);
            let events = self.events.clone();
            let closed = Arc::clone(&cell);
            std::thread::spawn(move || {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(wait))
                    .unwrap_or_else(|_| {
                        Err(NativeError::new(
                            "NATIVE_CLEANUP",
                            "Transport wait panicked",
                        ))
                    });
                let _ = events.send(Event::Run(Box::new(move |shared| {
                    // `.finally(() => { stdout.destroy(); stdin.destroy() })`
                    shared.with(|state| state.outgoing = None);
                    shared.pending.fetch_sub(1, Ordering::SeqCst);
                    closed.settle(outcome.map(|()| Value::Null));
                })));
            });
        }
        cell
    }

    /// `request`: wait behind an active cleanup, refuse a cancelled or closed
    /// connection, then send.
    fn request_task(
        self: &Arc<Self>,
        result: Arc<Cell>,
        method: String,
        params: Map<String, Value>,
        signal: CancelToken,
        call_id: Option<String>,
    ) {
        // `while (!signal.aborted && this.active?.kind === 'cleanup') await this.active.outcome`
        let cleanup = self.with(|state| {
            state
                .active
                .as_ref()
                .filter(|active| active.kind == RequestKind::Cleanup)
                .map(|active| Arc::clone(&active.outcome))
        });
        if let (false, Some(outcome)) = (signal.is_cancelled(), cleanup) {
            self.then(&outcome, move |shared, outcome| match outcome {
                Err(error) => result.settle(Err(error)),
                Ok(_) => shared.request_task(result, method, params, signal, call_id),
            });
            return;
        }
        if signal.is_cancelled() {
            result.settle(Err(NativeError::new(
                "NATIVE_CANCELLED",
                "Operation was cancelled before dispatch",
            )));
            return;
        }
        if self.with(|state| state.disposed()) {
            // `await this.dispose(); throw NATIVE_CLOSED`
            let disposal = self.dispose_promise();
            self.then(&disposal, move |_, outcome| {
                result.settle(Err(match outcome {
                    Err(error) => error,
                    Ok(_) => closed_error(),
                }));
            });
            return;
        }
        let sent = self.send(
            RequestKind::Request,
            &method,
            &params,
            Some(signal),
            call_id,
        );
        self.adopt(&sent, result);
    }

    /// `requestCleanup`: wait until nothing is active, then send; any failure fails the
    /// connection and settles after the transport's closure.
    fn request_cleanup_task(
        self: &Arc<Self>,
        result: Arc<Cell>,
        method: String,
        params: Map<String, Value>,
    ) {
        // `while (this.active) await this.active.outcome.catch(() => undefined)`
        let active = self.with(|state| {
            state
                .active
                .as_ref()
                .map(|active| Arc::clone(&active.outcome))
        });
        if let Some(outcome) = active {
            let caught = Cell::new();
            let settled = Arc::clone(&caught);
            self.then(&outcome, move |_, _| settled.settle(Ok(Value::Null)));
            self.then(&caught, move |shared, _| {
                shared.request_cleanup_task(result, method, params);
            });
            return;
        }
        let sent = self.send(RequestKind::Cleanup, &method, &params, None, None);
        self.then(&sent, move |shared, outcome| match outcome {
            Ok(value) => result.settle(Ok(value)),
            Err(error) => {
                shared.with(|state| state.fail(error.clone()));
                let closed = shared.wait_for_transport_close();
                let rejected = shared.reject_after_cleanup(error, &closed);
                shared.adopt(&rejected, result);
            }
        });
    }

    /// `dispose`: `this.disposal ??= Promise.resolve().then(async () => …)`.
    fn dispose_promise(self: &Arc<Self>) -> Arc<Cell> {
        let (cell, fresh) = self.with(|state| match &state.disposal {
            Some(cell) => (Arc::clone(cell), false),
            None => {
                let cell = Cell::new();
                state.disposal = Some(Arc::clone(&cell));
                (cell, true)
            }
        });
        if fresh {
            let done = Arc::clone(&cell);
            self.schedule(Box::new(move |shared| shared.dispose_body(done)));
        }
        cell
    }

    fn dispose_body(self: &Arc<Self>, done: Arc<Cell>) {
        // `this.active?.cancel?.()`
        let cleanups = self.with(|state| {
            let cancel = state
                .active
                .as_ref()
                .filter(|active| active.kind == RequestKind::Request)
                .map(|active| active.op);
            if let Some(op) = cancel {
                self.interrupt(state, op, cancelled_error());
            }
            state.cleanups.clone()
        });
        let count = cleanups.len();
        if count == 0 {
            self.schedule(Box::new(move |shared| {
                shared.dispose_finish(Vec::new(), done)
            }));
            return;
        }
        // `Promise.allSettled`: the outcomes in registration order, then the rest of the body.
        let settled: Arc<Mutex<(Vec<Option<Result<(), NativeError>>>, Option<Arc<Cell>>)>> =
            Arc::new(Mutex::new((vec![None; count], Some(done))));
        for (index, (_, cleanup)) in cleanups.into_iter().enumerate() {
            let settled = Arc::clone(&settled);
            // `Promise.resolve().then(() => cleanup(this.failure === undefined))`
            self.schedule(Box::new(move |shared| {
                let can_request = shared.with(|state| state.wire.failure().is_none());
                let step = guarded(move || cleanup(can_request));
                shared.drive(
                    step,
                    Box::new(move |shared, outcome| {
                        let mut settled = settled
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        settled.0[index] = Some(outcome);
                        if settled.0.iter().all(Option::is_some) {
                            let results = std::mem::take(&mut settled.0);
                            let done = settled.1.take().expect("settled once");
                            drop(settled);
                            shared.schedule(Box::new(move |shared| {
                                shared.dispose_finish(results, done);
                            }));
                        }
                    }),
                );
            }));
        }
    }

    /// After `Promise.allSettled`: invalidate, await the transport, and settle with every
    /// failure.
    fn dispose_finish(
        self: &Arc<Self>,
        results: Vec<Option<Result<(), NativeError>>>,
        done: Arc<Cell>,
    ) {
        let mut errors: Vec<NativeError> = results
            .into_iter()
            .filter_map(|outcome| outcome.and_then(Result::err))
            .collect();
        self.with(|state| state.cleanups.clear());
        // The pin writes the cancel frame synchronously before closing; the writer thread
        // is given until the grace deadline to put queued frames on the transport.
        self.flush();
        self.with(|state| state.fail(disposed_error()));
        let closed = self.wait_for_transport_close();
        self.then(&closed, move |shared, outcome| {
            if let Err(error) = outcome {
                errors.push(error);
            }
            // The pin's `Set` keeps each raised error once. The latched failure is the one
            // object several callbacks rethrow, so copies of it count once.
            let latched = shared.with(|state| state.wire.failure().cloned());
            let mut seen_latched = false;
            errors.retain(|error| {
                if Some(error) != latched.as_ref() {
                    return true;
                }
                !std::mem::replace(&mut seen_latched, true)
            });
            done.settle(match errors.into_iter().reduce(combine_failures) {
                Some(error) => Err(error),
                None => Ok(Value::Null),
            });
        });
    }

    /// Wait (bounded by the grace deadline) until the writer has written queued frames.
    fn flush(&self) {
        let until = Instant::now() + self.deadlines.grace;
        let mut progress = self
            .progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while !progress.failed && progress.written < progress.queued {
            let now = Instant::now();
            if now >= until {
                break;
            }
            progress = self
                .written
                .wait_timeout(progress, until - now)
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .0;
        }
    }

    /// Drive a cleanup callback's steps as microtasks and report its outcome.
    fn drive(
        self: &Arc<Self>,
        step: CleanupStep,
        done: Box<dyn FnOnce(&Arc<Shared>, Result<(), NativeError>) + Send>,
    ) {
        match step {
            CleanupStep::Done(outcome) => done(self, outcome),
            CleanupStep::Then(next) => self.schedule(Box::new(move |shared| {
                let step = guarded(next);
                shared.drive(step, done);
            })),
            CleanupStep::Await(pending, next) => self.then(&pending.0, move |shared, outcome| {
                let step = guarded(move || next(outcome));
                shared.drive(step, done);
            }),
        }
    }

    /// The event loop: one event (or due timer) at a time, then every microtask.
    fn run(self: Arc<Self>, events: mpsc::Receiver<Event>) {
        CURRENT.with(|current| {
            *current.borrow_mut() = Some(Home {
                id: self.id(),
                events: self.events.clone(),
            });
        });
        loop {
            loop {
                let task = self
                    .micro
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .pop_front();
                let Some(task) = task else { break };
                task(&self);
            }
            let (stopped, due) = self.with(|state| {
                (
                    state.stopping
                        && state.timers.is_empty()
                        && self.pending.load(Ordering::SeqCst) == 0,
                    state.next_due(),
                )
            });
            if stopped {
                break;
            }
            let now = Instant::now();
            let event = match due {
                Some((at, key)) if at <= now => {
                    if let Some(task) = self.with(|state| state.take_timer(key)) {
                        task(&self);
                    }
                    continue;
                }
                Some((at, _)) => match events.recv_timeout(at - now) {
                    Ok(event) => event,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                },
                None => match events.recv() {
                    Ok(event) => event,
                    Err(_) => break,
                },
            };
            match event {
                Event::Run(task) => task(&self),
                Event::Settle(cell, outcome) => cell.settle_now(outcome),
                Event::Stop => self.with(|state| {
                    state.stopping = true;
                    state.fail(closed_error());
                }),
            }
        }
        CURRENT.with(|current| *current.borrow_mut() = None);
    }
}

/// Run one step of a callback, turning a panic into its failure.
fn guarded(step: impl FnOnce() -> CleanupStep) -> CleanupStep {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(step)).unwrap_or_else(|_| {
        CleanupStep::Done(Err(NativeError::new(
            "NATIVE_CLEANUP",
            "Resource cleanup panicked",
        )))
    })
}

/// One Agent's ordered connection (`NativeClient`).
///
/// The client's state is owned by one event-loop thread, as the pin's client lives on
/// Node's event loop. The reader thread only posts received bytes, the writer thread
/// only writes queued frames, and callers post commands; the loop takes one event (or
/// due timer) at a time and then runs every queued microtask, so admission, replies,
/// invalidation and cleanup continuations follow the pin's macrotask and microtask
/// order. Registered cleanup callbacks run on the loop.
pub struct NativeConnection {
    shared: Arc<Shared>,
}

impl NativeConnection {
    /// Attach the reader at construction, as the original subscribes to stdout.
    /// `close` must unblock both streams (for sockets, `shutdown(Both)`).
    /// `wait_for_close` is the channel's `waitForClose`, awaited (once) by disposal and by
    /// a failed cleanup request before they settle.
    pub fn new<R, W>(
        mut reader: R,
        mut writer: W,
        close: Box<dyn FnOnce() + Send>,
        wait_for_close: WaitForClose,
        max_request_bytes: usize,
        max_response_bytes: usize,
        deadlines: NativeDeadlines,
    ) -> Self
    where
        R: Read + Send + 'static,
        W: Write + Send + 'static,
    {
        let (events, received) = mpsc::channel::<Event>();
        let (outgoing, frames) = mpsc::sync_channel::<Outgoing>(4);
        let shared = Arc::new(Shared {
            events: events.clone(),
            state: Mutex::new(LoopState {
                wire: NativeWire::new(max_request_bytes, max_response_bytes),
                active: None,
                ops: HashMap::new(),
                next_op: 0,
                disposal: None,
                transport: None,
                wait_for_close: Some(wait_for_close),
                closer: Some(close),
                outgoing: Some(outgoing),
                cleanups: Vec::new(),
                next_cleanup: 0,
                timers: Vec::new(),
                next_timer: 0,
                stopping: false,
                deferred: Vec::new(),
            }),
            micro: Mutex::new(VecDeque::new()),
            pending: AtomicUsize::new(0),
            progress: Mutex::new(WriteProgress::default()),
            written: Condvar::new(),
            deadlines,
        });
        let looping = Arc::clone(&shared);
        std::thread::spawn(move || looping.run(received));
        let reading = events.clone();
        std::thread::spawn(move || {
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                let failure = match reader.read(&mut buffer) {
                    Ok(0) => NativeError::new(
                        "NATIVE_EOF",
                        "Native connection ended; acquire fresh application handles",
                    ),
                    Ok(count) => {
                        let bytes = buffer[..count].to_vec();
                        let posted = reading.send(Event::Run(Box::new(move |shared| {
                            shared.receive(&bytes);
                        })));
                        if posted.is_err() {
                            return;
                        }
                        continue;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        NativeError::new("NATIVE_IO", &format!("Native connection failed: {error}"))
                    }
                };
                let _ = reading.send(Event::Run(Box::new(move |shared| {
                    shared.with(|state| state.fail(failure));
                })));
                return;
            }
        });
        let writing = Arc::downgrade(&shared);
        let failing = events;
        std::thread::spawn(move || {
            for frame in frames {
                let (bytes, message) = match &frame {
                    Outgoing::Request(bytes) => (bytes, "Writing a helper request failed"),
                    Outgoing::Cancel(bytes) => (bytes, "Sending native cancellation failed"),
                };
                let written = writer.write_all(bytes).and_then(|()| writer.flush());
                let Some(shared) = writing.upgrade() else {
                    return;
                };
                let mut progress = shared
                    .progress
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if written.is_err() {
                    progress.failed = true;
                    drop(progress);
                    shared.written.notify_all();
                    let _ = failing.send(Event::Run(Box::new(move |shared| {
                        shared.with(|state| state.fail(NativeError::new("NATIVE_IO", message)));
                    })));
                    return;
                }
                progress.written += 1;
                drop(progress);
                shared.written.notify_all();
            }
        });
        Self { shared }
    }

    /// Run `f` on the connection's loop and return its result.
    fn call<R: Send + 'static>(&self, f: impl FnOnce(&Arc<Shared>) -> R + Send + 'static) -> R {
        self.shared
            .call(f)
            .expect("the event loop runs while the connection exists")
    }

    fn on_loop(&self) -> bool {
        on_loop(self.shared.id())
    }

    /// The latched failure, if any.
    pub fn failure(&self) -> Option<NativeError> {
        self.call(|shared| shared.with(|state| state.wire.failure().cloned()))
    }

    /// `NativeClient.disposed` (failed, invalidated, or disposing).
    pub fn disposed(&self) -> bool {
        self.call(|shared| shared.with(|state| state.disposed()))
    }

    /// `registerCleanup`: run `cleanup` during [`Self::dispose`]; the returned closure
    /// unregisters it.
    ///
    /// # Errors
    /// `NATIVE_CLOSED` when the connection has failed or its disposal has begun.
    pub fn register_cleanup(
        &self,
        cleanup: Box<CleanupFn>,
    ) -> Result<Box<dyn FnOnce() + Send>, NativeError> {
        let cleanup: Arc<CleanupFn> = Arc::from(cleanup);
        let key = self.call(move |shared| {
            shared.with(|state| {
                if state.disposed() {
                    return Err(NativeError::new(
                        "NATIVE_CLOSED",
                        "Cannot register cleanup on a closing helper",
                    ));
                }
                state.next_cleanup += 1;
                state.cleanups.push((state.next_cleanup, cleanup));
                Ok(state.next_cleanup)
            })
        })?;
        let shared = Arc::downgrade(&self.shared);
        Ok(Box::new(move || {
            if let Some(shared) = shared.upgrade() {
                shared.call(move |shared| {
                    shared
                        .with(|state| state.cleanups.retain(|(registered, _)| *registered != key));
                });
            }
        }))
    }

    /// `NativeClient.dispose`: cancel the active request, settle every registered cleanup
    /// on the connection's loop, then invalidate and await the transport's closure. Every
    /// failure is kept; repeated calls share the first outcome.
    ///
    /// Registered cleanups must not call [`Self::request`] or [`Self::dispose`], and a step
    /// must not block on a cleanup request ([`PendingCleanup::wait`],
    /// [`Self::request_cleanup`]): it returns [`CleanupStep::Await`] instead, as the pin's
    /// callback awaits. A blocking step blocks the whole connection, as synchronous code
    /// blocks the pin's event loop.
    ///
    /// # Errors
    /// The cleanup or transport failure, or an `AggregateError` combining several.
    pub fn dispose(&self) -> Result<(), NativeError> {
        assert!(
            !self.on_loop(),
            "dispose must not be called from a cleanup step"
        );
        self.call(Shared::dispose_promise).wait().map(|_| ())
    }

    /// `NativeClient.invalidate`: reject everything after this point and close the transport.
    pub fn invalidate(&self) {
        self.call(|shared| shared.with(|state| state.fail(disposed_error())));
    }

    /// `NativeClient.request`: refuses a cancelled or closed connection before dispatch.
    /// Waits behind an active cleanup as the pin awaits its outcome: a rejected cleanup
    /// rejects this request with the same error, and cancellation is observed once the
    /// awaited cleanup settles.
    ///
    /// # Errors
    /// `NATIVE_CANCELLED` before dispatch, the awaited cleanup's rejection, `NATIVE_CLOSED`
    /// after a failure, or the send outcome.
    pub fn request(
        &self,
        method: &str,
        params: &Map<String, Value>,
        cancel: &CancelToken,
        call_id: Option<&str>,
    ) -> Result<Value, NativeError> {
        assert!(
            !self.on_loop(),
            "request must not be called from a cleanup step"
        );
        self.submit_request(method, params, cancel, call_id).wait()
    }

    /// Post a request and return its promise without waiting.
    fn submit_request(
        &self,
        method: &str,
        params: &Map<String, Value>,
        cancel: &CancelToken,
        call_id: Option<&str>,
    ) -> PendingCleanup {
        let (method, params, cancel) = (method.to_owned(), params.clone(), cancel.clone());
        let call_id = call_id.map(str::to_owned);
        PendingCleanup(self.call(move |shared| {
            let result = Cell::new();
            shared.request_task(Arc::clone(&result), method, params, cancel, call_id);
            result
        }))
    }

    /// `NativeClient.requestCleanup`: any failure invalidates the connection. Callers are
    /// admitted first come, first served once the active operation settles (the pin's
    /// `while (this.active) await`).
    ///
    /// # Errors
    /// The cleanup failure, which is also latched.
    pub fn request_cleanup(
        &self,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Value, NativeError> {
        self.begin_cleanup(method, params).wait()
    }

    /// The synchronous part of [`Self::request_cleanup`], for a cleanup step: take a place
    /// in the request queue and, when the wire is free, write the request now. The returned
    /// settlement waits for admission (if needed) and the reply.
    pub fn begin_cleanup(&self, method: &str, params: &Map<String, Value>) -> PendingCleanup {
        let (method, params) = (method.to_owned(), params.clone());
        PendingCleanup(self.call(move |shared| {
            let result = Cell::new();
            shared.request_cleanup_task(Arc::clone(&result), method, params);
            result
        }))
    }

    /// Test hook: deliver bytes as the reader would, ordered with the caller's commands.
    #[cfg(test)]
    fn inject(&self, bytes: &[u8]) {
        let bytes = bytes.to_vec();
        self.call(move |shared| shared.receive(&bytes));
    }
}

impl Drop for NativeConnection {
    fn drop(&mut self) {
        let _ = self.shared.events.send(Event::Stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Map<String, Value> {
        Map::new()
    }

    #[test]
    fn frames_requests_and_settles_matching_replies() {
        let mut wire = NativeWire::new(1024, 1024);
        let frame = wire
            .begin(RequestKind::Request, "a", "listApps", &params())
            .unwrap();
        assert_eq!(
            frame,
            b"{\"id\":\"a\",\"method\":\"listApps\",\"params\":{}}\n"
        );
        assert_eq!(
            wire.begin(RequestKind::Request, "b", "listApps", &params())
                .unwrap_err()
                .message,
            "NATIVE_BUSY: Await native operations sequentially"
        );
        assert!(wire.receive(b"{\"id\":\"a\",\"res").is_empty());
        assert_eq!(
            wire.receive(b"ult\":[1]}\n"),
            [WireOutcome::Resolved {
                id: "a".into(),
                result: json!([1])
            }]
        );
        wire.begin(RequestKind::Request, "c", "click", &params())
            .unwrap();
        assert_eq!(
            wire.receive(
                b"{\"id\":\"c\",\"error\":{\"code\":\"STALE_SNAPSHOT\",\"message\":\"m\"}}\n"
            ),
            [WireOutcome::Rejected {
                id: "c".into(),
                error: NativeError::new("STALE_SNAPSHOT", "m")
            }]
        );
        assert!(
            wire.failure().is_none(),
            "native refusals keep the connection"
        );
    }

    #[test]
    fn latches_protocol_and_limit_failures() {
        let mut wire = NativeWire::new(1024, 1024);
        wire.begin(RequestKind::Request, "a", "x", &params())
            .unwrap();
        let outcomes = wire.receive(b"{\"id\":\"zz\",\"result\":1}\n");
        assert_eq!(
            outcomes,
            [WireOutcome::Rejected {
                id: "a".into(),
                error: NativeError::new(
                    "NATIVE_PROTOCOL",
                    "Helper returned an invalid response; acquire fresh application handles"
                )
            }]
        );
        let mut wire = NativeWire::new(16, 8);
        assert_eq!(
            wire.begin(RequestKind::Request, "a", "x", &params())
                .unwrap_err()
                .code,
            "NATIVE_REQUEST_LIMIT"
        );
        assert!(wire.failure().is_none());
        assert_eq!(
            wire.begin(RequestKind::Cleanup, "a", "x", &params())
                .unwrap_err()
                .code,
            "NATIVE_REQUEST_LIMIT"
        );
        assert_eq!(wire.failure().unwrap().code, "NATIVE_REQUEST_LIMIT");
        let mut wire = NativeWire::new(1024, 8);
        wire.begin(RequestKind::Request, "a", "x", &params())
            .unwrap();
        assert!(
            matches!(&wire.receive(b"0123456789")[..], [WireOutcome::Rejected { error, .. }] if error.code == "NATIVE_RESPONSE_LIMIT")
        );
    }

    #[test]
    fn keeps_bounded_diagnostics_of_the_active_request() {
        let mut wire = NativeWire::new(1024, 1 << 20);
        wire.begin(RequestKind::Request, "s", "screenshot", &params())
            .unwrap();
        wire.receive(
            b"{\"type\":\"diagnostic\",\"requestId\":\"other\",\"stage\":\"x\",\"elapsedMs\":1}\n",
        );
        wire.receive(b"{\"type\":\"diagnostic\",\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2.5,\"extra\":1}\n");
        assert_eq!(
            wire.screenshot_diagnostics(),
            "[cua-screenshot] {\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2.5}"
        );
        for _ in 0..200 {
            wire.receive(b"{\"type\":\"diagnostic\",\"requestId\":\"s\",\"stage\":\"capture\",\"elapsedMs\":2}\n");
        }
        assert!(wire
            .screenshot_diagnostics()
            .starts_with("[Earlier screenshot diagnostic records were discarded"));
    }

    #[cfg(unix)]
    mod connection {
        use super::*;
        use std::io::{BufRead, BufReader};
        use std::os::unix::net::UnixStream;
        use std::sync::Weak;
        use std::thread::JoinHandle;

        struct Fixture {
            conn: Arc<NativeConnection>,
            frames: mpsc::Receiver<Value>,
            helper: UnixStream,
            closes: Arc<AtomicUsize>,
            /// Settles the transport's `waitForClose` (`f.finish()`), when it is held.
            finish: Option<mpsc::Sender<Result<(), NativeError>>>,
        }

        fn fixture(timeout_ms: u64, grace_ms: u64, max_response: usize) -> Fixture {
            fixture_with(timeout_ms, grace_ms, max_response, false)
        }

        /// `waiting`: the transport's closure is held until the test settles it.
        fn fixture_with(
            timeout_ms: u64,
            grace_ms: u64,
            max_response: usize,
            waiting: bool,
        ) -> Fixture {
            fixture_closing(timeout_ms, grace_ms, max_response, waiting, Box::new(|| {}))
        }

        /// `on_close` also runs when the transport is closed.
        fn fixture_closing(
            timeout_ms: u64,
            grace_ms: u64,
            max_response: usize,
            waiting: bool,
            on_close: Box<dyn FnOnce() + Send>,
        ) -> Fixture {
            let (agent, helper) = UnixStream::pair().unwrap();
            let (finish, finished) = mpsc::channel::<Result<(), NativeError>>();
            let wait_for_close: WaitForClose = if waiting {
                Box::new(move || finished.recv().unwrap_or(Ok(())))
            } else {
                Box::new(|| Ok(()))
            };
            let closes = Arc::new(AtomicUsize::new(0));
            let counted = Arc::clone(&closes);
            let closing = agent.try_clone().unwrap();
            let conn = NativeConnection::new(
                agent.try_clone().unwrap(),
                agent,
                Box::new(move || {
                    counted.fetch_add(1, Ordering::SeqCst);
                    let _ = closing.shutdown(std::net::Shutdown::Both);
                    on_close();
                }),
                wait_for_close,
                1024,
                max_response,
                NativeDeadlines {
                    timeout: Duration::from_millis(timeout_ms),
                    screenshot_timeout: Duration::from_millis(timeout_ms),
                    grace: Duration::from_millis(grace_ms),
                },
            );
            let (sender, frames) = mpsc::channel();
            let reading = helper.try_clone().unwrap();
            std::thread::spawn(move || {
                for line in BufReader::new(reading).lines() {
                    let Ok(line) = line else { break };
                    if sender.send(serde_json::from_str(&line).unwrap()).is_err() {
                        break;
                    }
                }
            });
            Fixture {
                conn: Arc::new(conn),
                frames,
                helper,
                closes,
                finish: waiting.then_some(finish),
            }
        }

        impl Fixture {
            fn request(
                &self,
                method: &'static str,
                cancel: &CancelToken,
            ) -> JoinHandle<Result<Value, NativeError>> {
                let conn = Arc::clone(&self.conn);
                let cancel = cancel.clone();
                std::thread::spawn(move || conn.request(method, &Map::new(), &cancel, None))
            }
            fn frame(&self) -> Value {
                self.frames.recv_timeout(Duration::from_secs(5)).unwrap()
            }
            fn no_frame(&self) {
                // A timeout, not a disconnected helper reader.
                assert!(matches!(
                    self.frames.recv_timeout(Duration::from_millis(50)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ));
            }
            /// After the connection closed its transport, the helper side sees nothing more
            /// (no frame; the stream may have ended).
            fn no_frame_after_close(&self) {
                assert!(!matches!(
                    self.frames.recv_timeout(Duration::from_millis(50)),
                    Ok(_)
                ));
            }
            fn send(&self, bytes: &[u8]) {
                (&self.helper).write_all(bytes).unwrap();
            }
            fn reply(&self, value: Value) {
                self.send(format!("{value}\n").as_bytes());
            }
        }

        // native-client.spec.ts:432
        #[test]
        fn invalidates_the_connection_on_an_invalid_response_before_releasing_the_caller() {
            for kind in [
                "malformed",
                "wrong-id",
                "both",
                "neither",
                "empty-code",
                "extra-field",
                "invalid-utf8",
                "extra-frame",
                "duplicate-reply",
            ] {
                let f = fixture(60_000, 10, 1024);
                let pending = f.request("listApps", &CancelToken::new());
                let id = f.frame()["id"].as_str().unwrap().to_owned();
                let ok = format!("{}\n", json!({"id": id, "result": []}));
                match kind {
                    "malformed" => f.send(b"{broken}\n"),
                    "wrong-id" => f.reply(json!({"id": "not-active", "result": []})),
                    "both" => f.reply(json!({"id": id, "result": [], "error": {"code": "failure", "message": "bad"}})),
                    "neither" => f.reply(json!({"id": id})),
                    "empty-code" => f.reply(json!({"id": id, "error": {"code": "", "message": "bad"}})),
                    "extra-field" => f.reply(json!({"id": id, "result": [], "extra": true})),
                    "invalid-utf8" => {
                        let mut bytes = format!("{{\"id\":\"{id}\",\"result\":\"").into_bytes();
                        bytes.push(0xff);
                        bytes.extend_from_slice(b"\"}\n");
                        f.send(&bytes);
                    }
                    "extra-frame" => f.send(format!("{ok}{{}}\n").as_bytes()),
                    _ => f.send(ok.repeat(2).as_bytes()),
                }
                let error = pending.join().unwrap().unwrap_err();
                assert_eq!(error.code, "NATIVE_PROTOCOL", "{kind}");
                assert!(f.conn.disposed(), "{kind}");
                assert_eq!(f.closes.load(Ordering::SeqCst), 1, "{kind}");
                let next = f
                    .conn
                    .request("listApps", &Map::new(), &CancelToken::new(), None);
                assert_eq!(next.unwrap_err().code, "NATIVE_CLOSED", "{kind}");
                f.no_frame_after_close();
            }
        }

        // native-client.spec.ts:529
        #[test]
        fn waits_for_cancellation_acknowledgement_and_keeps_the_connection() {
            let f = fixture(60_000, 1000, 1024);
            let cancel = CancelToken::new();
            let pending = f.request("screenshot", &cancel);
            let id = f.frame()["id"].clone();
            cancel.cancel();
            assert_eq!(f.frame(), json!({"type": "cancel", "id": id}));
            let busy = f
                .conn
                .request("getState", &Map::new(), &CancelToken::new(), None);
            assert_eq!(busy.unwrap_err().code, "NATIVE_BUSY");
            f.reply(json!({"id": id, "error": {"code": "NATIVE_CANCELLED", "message": "Capture stopped"}}));
            let error = pending.join().unwrap().unwrap_err();
            assert_eq!(
                error.message,
                "NATIVE_CANCELLED: Operation cancelled; inspect fresh state before retrying input"
            );
            assert!(!f.conn.disposed());
            let next = f.request("getState", &CancelToken::new());
            let id = f.frame()["id"].clone();
            f.reply(json!({"id": id, "result": {"snapshotId": "fresh"}}));
            assert_eq!(
                next.join().unwrap().unwrap(),
                json!({"snapshotId": "fresh"})
            );
            assert_eq!(f.closes.load(Ordering::SeqCst), 0);
        }

        // native-client.spec.ts:551
        #[test]
        fn rejects_a_pre_cancelled_operation_without_writing() {
            let f = fixture(60_000, 10, 1024);
            let cancel = CancelToken::new();
            cancel.cancel();
            let error = f
                .conn
                .request("click", &Map::new(), &cancel, None)
                .unwrap_err();
            assert_eq!(error.code, "NATIVE_CANCELLED");
            f.no_frame();
            assert!(!f.conn.disposed());
        }

        // native-client.spec.ts:580 and :630
        #[test]
        fn a_late_success_acknowledges_the_first_interruption_once() {
            let f = fixture(30, 2000, 1024);
            let cancel = CancelToken::new();
            let pending = f.request("screenshot", &cancel);
            let id = f.frame()["id"].clone();
            assert_eq!(f.frame(), json!({"type": "cancel", "id": id}));
            cancel.cancel();
            f.no_frame();
            f.reply(json!({"id": id, "result": {"data": "late-image"}}));
            let error = pending.join().unwrap().unwrap_err();
            assert_eq!(error.code, "NATIVE_TIMEOUT");
            assert!(!f.conn.disposed());
            assert_eq!(f.closes.load(Ordering::SeqCst), 0);
        }

        // native-client.spec.ts:608
        #[test]
        fn closes_only_after_the_cancellation_grace_expires() {
            let f = fixture(30, 40, 1024);
            let pending = f.request("screenshot", &CancelToken::new());
            let id = f.frame()["id"].clone();
            f.reply(json!({"type": "diagnostic", "requestId": id, "stage": "capture-image.begin", "elapsedMs": 1}));
            assert_eq!(f.frame()["type"], "cancel");
            let error = pending.join().unwrap().unwrap_err();
            assert_eq!(error.code, "NATIVE_CLEANUP");
            assert!(error.message.contains("capture-image.begin"));
            assert!(f.conn.disposed());
            assert_eq!(f.closes.load(Ordering::SeqCst), 1);
        }

        // Review blocker 3: a writer that never drains cannot hold the caller past both deadlines.
        #[test]
        fn deadlines_hold_while_the_transport_is_blocked() {
            struct Blocked;
            impl Write for Blocked {
                fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                    std::thread::sleep(Duration::from_secs(3600));
                    Ok(0)
                }
                fn flush(&mut self) -> std::io::Result<()> {
                    Ok(())
                }
            }
            let (agent, _helper) = UnixStream::pair().unwrap();
            let conn = NativeConnection::new(
                agent,
                Blocked,
                Box::new(|| {}),
                Box::new(|| Ok(())),
                1024,
                1024,
                NativeDeadlines {
                    timeout: Duration::from_millis(20),
                    screenshot_timeout: Duration::from_millis(20),
                    grace: Duration::from_millis(20),
                },
            );
            let started = Instant::now();
            let error = conn
                .request("listApps", &Map::new(), &CancelToken::new(), None)
                .unwrap_err();
            assert_eq!(error.code, "NATIVE_CLEANUP");
            assert!(started.elapsed() < Duration::from_secs(5));
        }

        // Review blocker 2: idle bytes are parsed and bounded on receipt.
        #[test]
        fn idle_failures_close_the_transport_before_the_next_request() {
            let f = fixture(60_000, 10, 64);
            f.send(&[b'x'; 100]);
            let started = Instant::now();
            while !f.conn.disposed() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(f.conn.failure().unwrap().code, "NATIVE_RESPONSE_LIMIT");
            assert_eq!(f.closes.load(Ordering::SeqCst), 1);
            let next = f
                .conn
                .request("listApps", &Map::new(), &CancelToken::new(), None);
            assert_eq!(next.unwrap_err().code, "NATIVE_CLOSED");
            f.no_frame_after_close();

            let f = fixture(60_000, 10, 1024);
            f.helper.shutdown(std::net::Shutdown::Write).unwrap();
            let started = Instant::now();
            while !f.conn.disposed() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(f.conn.failure().unwrap().code, "NATIVE_EOF");
        }

        #[test]
        fn cleanup_refusal_latches_the_native_error() {
            let f = fixture(60_000, 10, 1024);
            let conn = Arc::clone(&f.conn);
            let pending =
                std::thread::spawn(move || conn.request_cleanup("releaseHeldInputs", &Map::new()));
            let id = f.frame()["id"].clone();
            f.reply(json!({"id": id, "error": {"code": "INPUT_STUCK", "message": "m"}}));
            assert_eq!(pending.join().unwrap().unwrap_err().code, "INPUT_STUCK");
            assert_eq!(f.conn.failure().unwrap().code, "INPUT_STUCK");
            assert_eq!(f.closes.load(Ordering::SeqCst), 1);
        }

        // native-client.ts:140/248: cleanup waits for the active request to settle,
        // and ordinary requests wait behind an active cleanup; replies reach their own caller.
        #[test]
        fn orders_cleanup_after_the_active_request_and_requests_after_cleanup() {
            let f = fixture(60_000, 1000, 1024);
            let never = CancelToken::new();
            let first = f.request("listApps", &never);
            let first_id = f.frame()["id"].clone();
            let conn = Arc::clone(&f.conn);
            let cleanup =
                std::thread::spawn(move || conn.request_cleanup("releaseHeldInputs", &Map::new()));
            f.no_frame();
            assert!(!f.conn.disposed(), "cleanup must not latch NATIVE_BUSY");
            f.reply(json!({"id": first_id, "result": "first"}));
            assert_eq!(first.join().unwrap().unwrap(), "first");
            let cleanup_id = f.frame()["id"].clone();
            let second = f.request("listWindows", &never);
            f.no_frame();
            f.reply(json!({"id": cleanup_id, "result": []}));
            assert_eq!(cleanup.join().unwrap().unwrap(), json!([]));
            let second_id = f.frame()["id"].clone();
            f.reply(json!({"id": second_id, "result": "second"}));
            assert_eq!(second.join().unwrap().unwrap(), "second");
            assert!(!f.conn.disposed());
        }

        #[test]
        fn a_concurrent_request_is_refused_without_taking_the_active_reply() {
            let f = fixture(60_000, 1000, 1024);
            let never = CancelToken::new();
            let first = f.request("listApps", &never);
            let id = f.frame()["id"].clone();
            let busy = f.conn.request("listWindows", &Map::new(), &never, None);
            assert_eq!(busy.unwrap_err().code, "NATIVE_BUSY");
            f.reply(json!({"id": id, "result": 1}));
            assert_eq!(first.join().unwrap().unwrap(), 1);
            let next = f.request("listWindows", &never);
            let next_id = f.frame()["id"].clone();
            assert_ne!(next_id, id);
            f.reply(json!({"id": next_id, "result": 2}));
            assert_eq!(next.join().unwrap().unwrap(), 2);
        }

        // native-client.ts:140: the waiter awaits the cleanup's outcome, so cancellation is
        // observed only after the cleanup settles.
        #[test]
        fn cancellation_is_observed_after_the_awaited_cleanup_settles() {
            let f = fixture(60_000, 1000, 1024);
            let conn = Arc::clone(&f.conn);
            let cleanup =
                std::thread::spawn(move || conn.request_cleanup("releaseHeldInputs", &Map::new()));
            let cleanup_id = f.frame()["id"].clone();
            let cancel = CancelToken::new();
            let waiting = f.request("listApps", &cancel);
            f.no_frame();
            cancel.cancel();
            std::thread::sleep(Duration::from_millis(50));
            assert!(!waiting.is_finished(), "still awaiting the cleanup");
            f.reply(json!({"id": cleanup_id, "result": []}));
            cleanup.join().unwrap().unwrap();
            assert_eq!(
                waiting.join().unwrap().unwrap_err().code,
                "NATIVE_CANCELLED"
            );
            f.no_frame();
        }

        // Codex b3: a request waiting behind a failed cleanup gets that cleanup's error.
        #[test]
        fn a_request_behind_a_failed_cleanup_gets_its_error() {
            let f = fixture(60_000, 1000, 1024);
            let conn = Arc::clone(&f.conn);
            let cleanup =
                std::thread::spawn(move || conn.request_cleanup("releaseHeldInputs", &Map::new()));
            let cleanup_id = f.frame()["id"].clone();
            let waiting = f.request("listApps", &CancelToken::new());
            f.no_frame();
            f.reply(json!({"id": cleanup_id, "error": {"code": "INPUT_STUCK", "message": "m"}}));
            assert_eq!(cleanup.join().unwrap().unwrap_err().code, "INPUT_STUCK");
            let error = waiting.join().unwrap().unwrap_err();
            assert_eq!(
                (error.code.as_str(), error.message.as_str()),
                ("INPUT_STUCK", "INPUT_STUCK: m")
            );
        }

        // Codex b3: two cleanups admitted together queue; neither races into NATIVE_BUSY.
        #[test]
        fn concurrent_cleanups_queue_without_latching_busy() {
            let f = fixture(60_000, 1000, 1024);
            let never = CancelToken::new();
            let first = f.request("listApps", &never);
            let first_id = f.frame()["id"].clone();
            let cleanups: Vec<_> = (0..2)
                .map(|_| {
                    let conn = Arc::clone(&f.conn);
                    std::thread::spawn(move || {
                        conn.request_cleanup("releaseHeldInputs", &Map::new())
                    })
                })
                .collect();
            std::thread::sleep(Duration::from_millis(50));
            f.reply(json!({"id": first_id, "result": "first"}));
            assert_eq!(first.join().unwrap().unwrap(), "first");
            for _ in 0..2 {
                let id = f.frame()["id"].clone();
                f.no_frame();
                assert!(
                    !f.conn.disposed(),
                    "a queued cleanup must not latch NATIVE_BUSY"
                );
                f.reply(json!({"id": id, "result": []}));
            }
            for cleanup in cleanups {
                assert_eq!(cleanup.join().unwrap().unwrap(), json!([]));
            }
            assert!(!f.conn.disposed());
            assert!(
                never.inner.wakers.lock().unwrap().1.is_empty(),
                "listeners removed per call"
            );
        }

        // Codex b3: every admission owns its completion, so a reused call id reaches only
        // the invocation that is active.
        #[test]
        fn a_reused_call_id_keeps_each_invocations_reply() {
            let f = fixture(60_000, 1000, 1024);
            for expected in ["first", "second"] {
                let pending = f.conn.submit_request(
                    "listApps",
                    &Map::new(),
                    &CancelToken::new(),
                    Some("same"),
                );
                assert_eq!(f.frame()["id"], "same");
                f.conn
                    .inject(format!("{}\n", json!({"id": "same", "result": expected})).as_bytes());
                assert_eq!(pending.wait().unwrap(), expected);
            }
        }

        // native-client.ts:273/313: disposal cancels the active request, awaits every
        // registered cleanup and returns its failure; registration then refuses. The
        // cancelled request's reply arrives while the cleanup still waits.
        #[test]
        fn dispose_settles_cleanups_and_collects_their_failure() {
            let f = fixture(60_000, 1000, 1024);
            let never = CancelToken::new();
            let active = f.conn.submit_request("listApps", &Map::new(), &never, None);
            let active_id = f.frame()["id"].clone();
            let calls = Arc::new(Mutex::new(Vec::new()));
            let seen = Arc::clone(&calls);
            let (release, released) = settlement();
            let released = Mutex::new(Some(released));
            let _registered = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    CleanupStep::Await(
                        released.lock().unwrap().take().unwrap(),
                        Box::new(|_| CleanupStep::Done(Err(NativeError::new("INPUT_STUCK", "m")))),
                    )
                }))
                .unwrap();
            let removed = f
                .conn
                .register_cleanup(Box::new(|_| panic!("unregistered cleanups never run")))
                .unwrap();
            removed();
            let conn = Arc::clone(&f.conn);
            let disposing = std::thread::spawn(move || conn.dispose());
            assert_eq!(f.frame(), json!({"type": "cancel", "id": active_id}));
            f.conn
                .inject(format!("{}\n", json!({"id": active_id, "result": []})).as_bytes());
            release.settle(Ok(Value::Null));
            assert_eq!(disposing.join().unwrap().unwrap_err().code, "INPUT_STUCK");
            let joined = active.wait().unwrap_err();
            assert_eq!(joined.code, "AggregateError");
            assert!(joined
                .message
                .contains("Operation: NativeError: NATIVE_CANCELLED"));
            assert!(joined.message.contains("Cleanup: NativeError: INPUT_STUCK"));
            assert_eq!(*calls.lock().unwrap(), [true]);
            assert_eq!(f.conn.dispose().unwrap_err().code, "INPUT_STUCK");
            assert!(f.conn.disposed());
            assert_eq!(
                f.conn
                    .register_cleanup(Box::new(|_| CleanupStep::Done(Ok(()))))
                    .err()
                    .unwrap()
                    .code,
                "NATIVE_CLOSED"
            );
        }

        // native-client.spec.ts:354: a fatal ordinary request starts and joins disposal,
        // which runs the registered cleanup (without requests) and awaits the transport's
        // closure; the request keeps the native failure when the cleanup reports the same
        // failure, and returns the cleanup's aggregate when it includes the native failure.
        #[test]
        fn a_fatal_request_joins_disposal_and_keeps_the_native_failure() {
            for additional in [false, true] {
                let mut f = fixture_with(60_000, 1000, 1024, true);
                let conn = Arc::downgrade(&f.conn);
                let modes = Arc::new(Mutex::new(Vec::new()));
                let seen = Arc::clone(&modes);
                // The pin's `new AggregateError([original, local], 'Resource cleanup failed')`:
                // a Rust `NativeError` carries no member list.
                let combined = NativeError {
                    code: "AggregateError".into(),
                    message: "Resource cleanup failed".into(),
                };
                let raised = combined.clone();
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |can_request| {
                        seen.lock().unwrap().push(can_request);
                        let original = conn.upgrade().unwrap().failure().unwrap();
                        CleanupStep::Done(Err(if additional { raised.clone() } else { original }))
                    }))
                    .unwrap();
                let pending = f.request("getState", &CancelToken::new());
                f.frame();
                f.helper.shutdown(std::net::Shutdown::Write).unwrap();
                std::thread::sleep(Duration::from_millis(50));
                assert!(
                    !pending.is_finished(),
                    "the request waits for the transport's closure"
                );
                assert_eq!(*modes.lock().unwrap(), [false]);
                f.finish.take().unwrap().send(Ok(())).unwrap();
                let error = pending.join().unwrap().unwrap_err();
                if additional {
                    // Recorded difference: the pin rejects with `combined` itself, because
                    // its member list includes the original. Rust cannot see membership and
                    // wraps both.
                    assert_eq!(f.conn.dispose().unwrap_err(), combined);
                    assert_eq!(error.code, "AggregateError");
                    assert!(error.message.contains("Operation: NativeError: NATIVE_EOF"));
                    assert!(error
                        .message
                        .contains("Cleanup: NativeError: Resource cleanup failed"));
                } else {
                    assert_eq!(error.code, "NATIVE_EOF");
                    assert_eq!(f.conn.dispose().unwrap_err(), error);
                }
            }
        }

        // native-client.spec.ts:368: cleanups start in registration order, so the first
        // writes its release; after the native refusal the second settles without
        // another write; disposal awaits the transport and reports the refusal once.
        #[test]
        fn settles_queued_cleanup_registrations_without_another_write_after_a_refusal() {
            let mut f = fixture_with(60_000, 1000, 1024, true);
            let settled = Arc::new(Mutex::new(Vec::new()));
            for run_id in ["first", "second"] {
                let conn = Arc::downgrade(&f.conn);
                let settled = Arc::clone(&settled);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let mut params = Map::new();
                        params.insert("runId".into(), json!(run_id));
                        let pending = conn
                            .upgrade()
                            .unwrap()
                            .begin_cleanup("releaseHeldKeys", &params);
                        let settled = Arc::clone(&settled);
                        CleanupStep::Await(
                            pending,
                            Box::new(move |outcome| {
                                settled.lock().unwrap().push(run_id);
                                CleanupStep::Done(outcome.map(|_| ()))
                            }),
                        )
                    }))
                    .unwrap();
            }
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            let first = f.frame();
            assert_eq!(first["params"]["runId"], "first");
            f.reply(json!({"id": first["id"], "error": {"code": "RELEASE_REFUSED", "message": "first release failed"}}));
            std::thread::sleep(Duration::from_millis(30));
            assert_eq!(f.closes.load(Ordering::SeqCst), 1);
            assert!(!closing.is_finished(), "disposal awaits the transport");
            f.finish.take().unwrap().send(Ok(())).unwrap();
            assert_eq!(closing.join().unwrap().unwrap_err().code, "RELEASE_REFUSED");
            f.no_frame_after_close();
            let mut settled = settled.lock().unwrap().clone();
            settled.sort_unstable();
            assert_eq!(settled, ["first", "second"]);
        }

        // native-client.ts:313: with no cleanups, disposal still queues the active
        // request's cancel frame before invalidation, and returns the transport's failure.
        #[test]
        fn dispose_cancels_first_and_returns_the_transport_failure() {
            let mut f = fixture_with(60_000, 1000, 1024, true);
            let active = f.request("listApps", &CancelToken::new());
            let id = f.frame()["id"].clone();
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            assert_eq!(f.frame(), json!({"type": "cancel", "id": id}));
            std::thread::sleep(Duration::from_millis(30));
            assert!(!closing.is_finished(), "disposal awaits the transport");
            let refused = NativeError::new("NATIVE_CLEANUP", "peer did not acknowledge close");
            f.finish.take().unwrap().send(Err(refused.clone())).unwrap();
            assert_eq!(closing.join().unwrap().unwrap_err(), refused);
            assert_eq!(f.conn.dispose().unwrap_err(), refused);
            let error = active.join().unwrap().unwrap_err();
            assert_eq!(error.code, "AggregateError");
            assert!(error
                .message
                .contains("Cleanup: NativeError: NATIVE_CLEANUP"));
        }

        // Codex b6: callbacks start in registration order, and one that waits for a later
        // callback's cleanup request does not hold that request back (the pin starts the
        // next callback when the previous one yields).
        #[test]
        fn a_waiting_callback_lets_later_callbacks_request() {
            let f = fixture(60_000, 1000, 1024);
            let started = Arc::new(Mutex::new(Vec::new()));
            let (signal, signalled) = mpsc::channel::<()>();
            let (signal, signalled) = (
                Arc::new(Mutex::new(signal)),
                Arc::new(Mutex::new(signalled)),
            );
            let seen = Arc::clone(&started);
            let _a = f
                .conn
                .register_cleanup(Box::new(move |_| {
                    seen.lock().unwrap().push("a");
                    let signalled = Arc::clone(&signalled);
                    CleanupStep::Await(
                        PendingCleanup::from_wait(move || {
                            signalled
                                .lock()
                                .unwrap()
                                .recv_timeout(Duration::from_secs(5))
                                .map(|()| Value::Null)
                                .map_err(|_| NativeError::new("DEADLOCK", "a was never resumed"))
                        }),
                        Box::new(|outcome| CleanupStep::Done(outcome.map(|_| ()))),
                    )
                }))
                .unwrap();
            let seen = Arc::clone(&started);
            let conn = Arc::downgrade(&f.conn);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |_| {
                    seen.lock().unwrap().push("b");
                    let pending = conn
                        .upgrade()
                        .unwrap()
                        .begin_cleanup("releaseHeldKeys", &Map::new());
                    let signal = Arc::clone(&signal);
                    CleanupStep::Await(
                        pending,
                        Box::new(move |outcome| {
                            signal.lock().unwrap().send(()).unwrap();
                            CleanupStep::Done(outcome.map(|_| ()))
                        }),
                    )
                }))
                .unwrap();
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            let frame = f.frame();
            assert_eq!(frame["method"], "releaseHeldKeys");
            f.reply(json!({"id": frame["id"], "result": []}));
            assert_eq!(closing.join().unwrap(), Ok(()));
            assert_eq!(*started.lock().unwrap(), ["a", "b"]);
        }

        // Codex b6: `can_request` is read when each callback starts.
        #[test]
        fn can_request_is_read_when_each_callback_starts() {
            let f = fixture(60_000, 1000, 1024);
            let modes = Arc::new(Mutex::new(Vec::new()));
            let conn = Arc::downgrade(&f.conn);
            let seen = Arc::clone(&modes);
            let _a = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    conn.upgrade().unwrap().invalidate();
                    CleanupStep::Done(Ok(()))
                }))
                .unwrap();
            let seen = Arc::clone(&modes);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    CleanupStep::Done(Ok(()))
                }))
                .unwrap();
            assert_eq!(f.conn.dispose(), Ok(()));
            assert_eq!(*modes.lock().unwrap(), [true, false]);
        }

        /// How a recorded callback reaches its cleanup request (probes/b7-order.tail.ts).
        #[derive(Clone, Copy)]
        enum Shape {
            /// `await request()`.
            Now,
            /// `await Promise.resolve().then(async () => request())` (held-input `close`).
            Hop,
            /// `await Promise.resolve(); await Promise.resolve().then(async () => request())`.
            Hop2,
            /// `await request(); await request(second)`.
            Twice,
        }

        fn order(shapes: &[Shape]) -> String {
            let f = fixture(60_000, 1000, 1024);
            let log = Arc::new(Mutex::new(Vec::new()));
            for (index, shape) in shapes.iter().copied().enumerate() {
                let name = char::from(b'a' + u8::try_from(index).unwrap()).to_string();
                let conn = Arc::downgrade(&f.conn);
                let log = Arc::clone(&log);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        log.lock().unwrap().push(format!("start {name}"));
                        let conn = conn.clone();
                        let request = move |run_id: String| {
                            let mut params = Map::new();
                            params.insert("runId".into(), json!(run_id));
                            conn.upgrade()
                                .unwrap()
                                .begin_cleanup("releaseHeldKeys", &params)
                        };
                        let done: Box<
                            dyn FnOnce(Result<Value, NativeError>) -> CleanupStep + Send,
                        > = Box::new(|outcome| CleanupStep::Done(outcome.map(|_| ())));
                        let name = name.clone();
                        match shape {
                            Shape::Now => CleanupStep::Await(request(name), done),
                            Shape::Hop => CleanupStep::Then(Box::new(move || {
                                CleanupStep::Await(request(name), done)
                            })),
                            Shape::Hop2 => CleanupStep::Then(Box::new(move || {
                                CleanupStep::Then(Box::new(move || {
                                    CleanupStep::Await(request(name), done)
                                }))
                            })),
                            Shape::Twice => {
                                let second = format!("{name}2");
                                let again = request.clone();
                                CleanupStep::Await(
                                    request(name),
                                    Box::new(move |_| CleanupStep::Await(again(second), done)),
                                )
                            }
                        }
                    }))
                    .unwrap();
            }
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            let mut requested = Vec::new();
            while let Ok(frame) = f.frames.recv_timeout(Duration::from_millis(300)) {
                requested.push(frame["params"]["runId"].as_str().unwrap().to_owned());
                f.reply(json!({"id": frame["id"], "result": []}));
            }
            assert_eq!(closing.join().unwrap(), Ok(()));
            let mut log = log.lock().unwrap().clone();
            log.extend(requested);
            log.join(" ")
        }

        // Codex b7: the wire order of disposal's cleanup requests follows the pin's
        // microtask order, recorded from the pin (probes/b7-order-results.txt). A held-input
        // close defers its request one turn, so an immediate later request goes first.
        #[test]
        fn cleanup_requests_follow_the_pins_microtask_order() {
            use Shape::{Hop, Hop2, Now, Twice};
            for (shapes, expected) in [
                (&[Hop, Now][..], "start a start b b a"),
                (&[Now, Hop][..], "start a start b a b"),
                (&[Now, Now][..], "start a start b a b"),
                (&[Hop2, Hop, Now][..], "start a start b start c c b a"),
                (&[Twice, Now][..], "start a start b a b a2"),
                (&[Hop, Hop][..], "start a start b a b"),
            ] {
                assert_eq!(order(shapes), expected);
            }
        }

        // Codex b7: a held-input owner registered first and an immediate cleanup registered
        // after it. The owner's close defers its release one turn (held-inputs.ts:60), so
        // the immediate request is written first, as in the pin.
        #[test]
        fn a_held_input_close_lets_an_immediate_later_request_go_first() {
            use super::super::super::abort::AbortSignal;
            use super::super::super::held_inputs::{HeldInputClient, HeldInputOwners};
            struct Client(Arc<NativeConnection>);
            impl HeldInputClient for Client {
                fn request(&self, _: &str, _: &AbortSignal) -> Result<Value, NativeError> {
                    unreachable!("not used by close")
                }
                fn begin_cleanup(self: Arc<Self>, method: &str) -> PendingCleanup {
                    self.0.begin_cleanup(method, &Map::new())
                }
                fn register_cleanup(
                    &self,
                    cleanup: Box<CleanupFn>,
                ) -> Result<Box<dyn FnOnce() + Send>, NativeError> {
                    self.0.register_cleanup(cleanup)
                }
            }
            let f = fixture(60_000, 1000, 1024);
            let owners = HeldInputOwners::<u32>::new(Arc::new(|_, _| {}), Arc::new(|_, _| {}));
            let client: Arc<dyn HeldInputClient> = Arc::new(Client(Arc::clone(&f.conn)));
            owners.ready(&1).unwrap().track(&client, false).unwrap();
            let conn = Arc::downgrade(&f.conn);
            let _immediate = f
                .conn
                .register_cleanup(Box::new(move |_| {
                    let pending = conn
                        .upgrade()
                        .unwrap()
                        .begin_cleanup("releaseHeldKeys", &Map::new());
                    CleanupStep::Await(
                        pending,
                        Box::new(|outcome| CleanupStep::Done(outcome.map(|_| ()))),
                    )
                }))
                .unwrap();
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            let first = f.frame();
            assert_eq!(first["method"], "releaseHeldKeys");
            f.reply(json!({"id": first["id"], "result": []}));
            let second = f.frame();
            assert_eq!(second["method"], "releaseHeldInputs");
            f.reply(json!({"id": second["id"], "result": []}));
            assert_eq!(closing.join().unwrap(), Ok(()));
        }

        fn begin(conn: &Weak<NativeConnection>, run_id: &str) -> PendingCleanup {
            let mut params = Map::new();
            params.insert("runId".into(), json!(run_id));
            conn.upgrade()
                .unwrap()
                .begin_cleanup("releaseHeldKeys", &params)
        }

        fn settle_step() -> Box<dyn FnOnce(Outcome) -> CleanupStep + Send> {
            Box::new(|outcome| CleanupStep::Done(outcome.map(|_| ())))
        }

        /// Reply to every request until none arrives for a while; the run ids in order.
        fn answer_all(f: &Fixture) -> Vec<String> {
            let mut requested = Vec::new();
            while let Ok(frame) = f.frames.recv_timeout(Duration::from_millis(300)) {
                requested.push(frame["params"]["runId"].as_str().unwrap().to_owned());
                f.reply(json!({"id": frame["id"], "result": []}));
            }
            requested
        }

        // Codex b8, recorded against the pin: A awaits a gate; B settles the gate, yields
        // one turn and requests B; A requests A when it resumes. The pin writes A, B, for
        // a resolved gate and for a rejection A catches: A's reaction is queued when the
        // gate settles, ahead of B's later turn.
        #[test]
        fn a_settled_wait_keeps_its_place_ahead_of_a_later_turn() {
            for reject in [false, true] {
                let f = fixture(60_000, 1000, 1024);
                let (settle, gate) = settlement();
                let (settle, gate) = (Mutex::new(Some(settle)), Mutex::new(Some(gate)));
                let conn = Arc::downgrade(&f.conn);
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let conn = conn.clone();
                        CleanupStep::Await(
                            gate.lock().unwrap().take().unwrap(),
                            // A catches a rejected gate and requests either way.
                            Box::new(move |_| CleanupStep::Await(begin(&conn, "a"), settle_step())),
                        )
                    }))
                    .unwrap();
                let conn = Arc::downgrade(&f.conn);
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let outcome = if reject {
                            Err(NativeError::new("GATE", "closed"))
                        } else {
                            Ok(Value::Null)
                        };
                        settle.lock().unwrap().take().unwrap().settle(outcome);
                        let conn = conn.clone();
                        CleanupStep::Then(Box::new(move || {
                            CleanupStep::Await(begin(&conn, "b"), settle_step())
                        }))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer_all(&f), ["a", "b"], "reject={reject}");
                assert_eq!(closing.join().unwrap(), Ok(()));
            }
        }

        // Codex b8, recorded against the pin: one callback begins X, A and B and awaits B
        // first. The pin writes X, A, B and disposal completes: a queued request progresses
        // whoever waits on it, also after its handle was dropped.
        #[test]
        fn queued_requests_progress_whoever_waits() {
            for drop_a in [false, true] {
                let f = fixture(60_000, 1000, 1024);
                let held = Arc::new(Mutex::new(Vec::new()));
                let conn = Arc::downgrade(&f.conn);
                let keeping = Arc::clone(&held);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let x = begin(&conn, "x");
                        let a = begin(&conn, "a");
                        let b = begin(&conn, "b");
                        keeping.lock().unwrap().push(x);
                        if !drop_a {
                            keeping.lock().unwrap().push(a);
                        }
                        CleanupStep::Await(b, settle_step())
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer_all(&f), ["x", "a", "b"], "drop_a={drop_a}");
                assert_eq!(closing.join().unwrap(), Ok(()));
            }
        }

        // Codex b8: a helper refusal is an event, so it cannot change `can_request` for a
        // callback already queued in the turn that wrote the request.
        #[test]
        fn can_request_ignores_failures_delivered_during_the_turn() {
            let f = fixture(60_000, 1000, 1024);
            let modes = Arc::new(Mutex::new(Vec::new()));
            let conn = Arc::downgrade(&f.conn);
            let seen = Arc::clone(&modes);
            let _a = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    let pending = begin(&conn, "a");
                    CleanupStep::Await(pending, Box::new(|_| CleanupStep::Done(Ok(()))))
                }))
                .unwrap();
            let seen = Arc::clone(&modes);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    CleanupStep::Done(Ok(()))
                }))
                .unwrap();
            let conn = Arc::clone(&f.conn);
            let closing = std::thread::spawn(move || conn.dispose());
            let frame = f.frame();
            f.reply(
                json!({"id": frame["id"], "error": {"code": "RELEASE_REFUSED", "message": "no"}}),
            );
            assert_eq!(closing.join().unwrap(), Ok(()));
            assert_eq!(*modes.lock().unwrap(), [true, true]);
        }
        /// Reply to `count` requests as they arrive; their run ids in order.
        fn answer(f: &Fixture, count: usize) -> Vec<String> {
            (0..count)
                .map(|_| {
                    let frame = f.frame();
                    // The transport may already be closed; the reply is then lost.
                    let _ = (&f.helper).write_all(
                        format!("{}\n", json!({"id": frame["id"], "result": []})).as_bytes(),
                    );
                    frame["params"]["runId"].as_str().unwrap().to_owned()
                })
                .collect()
        }

        /// Join a disposal, failing (instead of hanging) when it does not finish.
        fn join_disposal(f: &Fixture) -> Result<(), NativeError> {
            let conn = Arc::clone(&f.conn);
            let (done, finished) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = done.send(conn.dispose());
            });
            // The diagnostic reads only an atomic counter, never the state under test.
            finished
                .recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|_| {
                    panic!(
                        "disposal did not finish (transport closes: {})",
                        f.closes.load(Ordering::SeqCst)
                    )
                })
        }

        // Codex b9 blocker 1: a reader failure's transport closer settles a gate a cleanup
        // awaits while other settlements arrive. The closer runs after the connection lock
        // is released, and the driver never holds its queue lock while taking the
        // connection lock, so disposal cannot hang.
        #[test]
        fn a_failure_closer_may_settle_an_awaited_gate() {
            for iteration in 0..200 {
                let (settle, gate) = settlement();
                let f = fixture_closing(
                    60_000,
                    1000,
                    1024,
                    false,
                    Box::new(move || settle.settle(Ok(Value::Null))),
                );
                let gate = Mutex::new(Some(gate));
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        CleanupStep::Await(gate.lock().unwrap().take().unwrap(), settle_step())
                    }))
                    .unwrap();
                let helper = Mutex::new(Some(f.helper.try_clone().unwrap()));
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let helper = helper.lock().unwrap().take().unwrap();
                        // An oversized reply fails the reader while other settlements
                        // arrive.
                        CleanupStep::Await(
                            PendingCleanup::from_wait(move || {
                                (&helper).write_all(&[b'x'; 2048]).unwrap();
                                Ok(Value::Null)
                            }),
                            settle_step(),
                        )
                    }))
                    .unwrap();
                for _ in 0..3 {
                    let _c = f
                        .conn
                        .register_cleanup(Box::new(|_| {
                            CleanupStep::Await(
                                PendingCleanup::from_wait(|| Ok(Value::Null)),
                                Box::new(|_| {
                                    CleanupStep::Await(
                                        PendingCleanup::from_wait(|| Ok(Value::Null)),
                                        settle_step(),
                                    )
                                }),
                            )
                        }))
                        .unwrap();
                }
                assert_eq!(join_disposal(&f), Ok(()), "iteration {iteration}");
                assert_eq!(f.closes.load(Ordering::SeqCst), 1);
                assert_eq!(f.conn.failure().unwrap().code, "NATIVE_RESPONSE_LIMIT");
            }
        }

        // Codex b9 blocker 2, recorded against the pin: A begins X, awaits it, then
        // requests A; B yields one turn, then requests B. X's reply is an event for a later
        // turn, so B goes first: the pin writes X, B, A. Here X's reply arrives while A's
        // first step still runs.
        #[test]
        fn an_early_reply_waits_for_the_turn_to_drain() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let conn = Arc::downgrade(&f.conn);
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let x = begin(&conn, "x");
                        let conn = conn.clone();
                        CleanupStep::Await(
                            x,
                            Box::new(move |_| CleanupStep::Await(begin(&conn, "a"), settle_step())),
                        )
                    }))
                    .unwrap();
                let conn = Arc::downgrade(&f.conn);
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let conn = conn.clone();
                        CleanupStep::Then(Box::new(move || {
                            CleanupStep::Await(begin(&conn, "b"), settle_step())
                        }))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 3), ["x", "b", "a"], "iteration {iteration}");
                assert_eq!(closing.join().unwrap(), Ok(()));
            }
        }

        // Codex b9 blocker 2: a settlement made on another thread before the await
        // registers is still an event for a later turn, so B's turn goes first.
        #[test]
        fn a_settlement_made_elsewhere_stays_an_event_when_observed_late() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let conn = Arc::downgrade(&f.conn);
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let early = PendingCleanup::from_wait(|| Ok(Value::Null));
                        let conn = conn.clone();
                        CleanupStep::Await(
                            early,
                            Box::new(move |_| CleanupStep::Await(begin(&conn, "a"), settle_step())),
                        )
                    }))
                    .unwrap();
                let conn = Arc::downgrade(&f.conn);
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let conn = conn.clone();
                        CleanupStep::Then(Box::new(move || {
                            CleanupStep::Await(begin(&conn, "b"), settle_step())
                        }))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 2), ["b", "a"], "iteration {iteration}");
                assert_eq!(closing.join().unwrap(), Ok(()));
            }
        }

        // Codex b9 blocker 3, recorded against the pin: one callback begins X, A and B,
        // awaits X, then invalidates. With each reply in its own event the pin writes X, A
        // and both A and B reject with NATIVE_DISPOSED: A's reply is handled only after
        // X's continuation ran, and B never reaches the helper.
        #[test]
        fn the_next_reply_waits_for_the_previous_settlements_continuation() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let held = Arc::new(Mutex::new(Vec::new()));
                let conn = Arc::downgrade(&f.conn);
                let keeping = Arc::clone(&held);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let x = begin(&conn, "x");
                        keeping.lock().unwrap().push(begin(&conn, "a"));
                        keeping.lock().unwrap().push(begin(&conn, "b"));
                        let conn = conn.clone();
                        CleanupStep::Await(
                            x,
                            Box::new(move |_| {
                                conn.upgrade().unwrap().invalidate();
                                CleanupStep::Done(Ok(()))
                            }),
                        )
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 2), ["x", "a"], "iteration {iteration}");
                f.no_frame_after_close();
                assert_eq!(closing.join().unwrap(), Ok(()));
                for pending in std::mem::take(&mut *held.lock().unwrap()) {
                    assert_eq!(pending.wait().unwrap_err().code, "NATIVE_DISPOSED");
                }
            }
        }

        // Codex b9/b10, recorded against the pin: with cleanup X active, cleanup A queued and
        // then ordinary requests R and S waiting, the pin writes X, R, A and rejects S with
        // NATIVE_BUSY: R and S await X's outcome directly (R first), A through `.catch()`,
        // one turn later. Commands are posted in a fixed order before X's reply.
        #[test]
        fn waiting_requests_go_ahead_of_a_queued_cleanup_in_order() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let conn = Arc::downgrade(&f.conn);
                let x = begin(&conn, "x");
                let first = f.frame();
                assert_eq!(first["params"]["runId"], "x");
                let a = begin(&conn, "a");
                let never = CancelToken::new();
                let r = f.conn.submit_request("listApps", &Map::new(), &never, None);
                let s = f
                    .conn
                    .submit_request("listWindows", &Map::new(), &never, None);
                f.conn
                    .inject(format!("{}\n", json!({"id": first["id"], "result": []})).as_bytes());
                let second = f.frame();
                assert_eq!(second["method"], "listApps", "iteration {iteration}");
                assert_eq!(s.wait().unwrap_err().code, "NATIVE_BUSY");
                f.reply(json!({"id": second["id"], "result": "apps"}));
                let third = f.frame();
                assert_eq!(third["params"]["runId"], "a", "iteration {iteration}");
                f.reply(json!({"id": third["id"], "result": []}));
                assert!(x.wait().is_ok());
                assert_eq!(r.wait(), Ok(json!("apps")));
                assert!(a.wait().is_ok());
            }
        }

        // Codex b9: a cleanup request refused before dispatch (over the byte limit) fails
        // the connection within its callback, so the next callback starts with
        // `can_request` false. The pin records [true, false].
        #[test]
        fn a_refused_cleanup_frame_fails_the_next_callbacks_can_request() {
            let f = fixture(60_000, 1000, 1024);
            let modes = Arc::new(Mutex::new(Vec::new()));
            let conn = Arc::downgrade(&f.conn);
            let seen = Arc::clone(&modes);
            let _a = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    let pending = begin(&conn, &"x".repeat(2048));
                    CleanupStep::Await(pending, Box::new(|_| CleanupStep::Done(Ok(()))))
                }))
                .unwrap();
            let seen = Arc::clone(&modes);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    CleanupStep::Done(Ok(()))
                }))
                .unwrap();
            assert_eq!(f.conn.dispose(), Ok(()));
            assert_eq!(*modes.lock().unwrap(), [true, false]);
            assert_eq!(f.conn.failure().unwrap().code, "NATIVE_REQUEST_LIMIT");
            f.no_frame_after_close();
        }
        // Codex b10, recorded against the pin: one callback begins X and A and awaits X;
        // X's continuation begins B and invalidates. A was written when X's reply was
        // handled; however fast A's reply comes, it is handled after the invalidation. The
        // pin writes X, A and rejects A and B with NATIVE_DISPOSED.
        #[test]
        fn a_continuation_that_invalidates_keeps_later_requests_off_the_wire() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let held = Arc::new(Mutex::new(Vec::new()));
                let conn = Arc::downgrade(&f.conn);
                let keeping = Arc::clone(&held);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let x = begin(&conn, "x");
                        keeping.lock().unwrap().push(begin(&conn, "a"));
                        let conn = conn.clone();
                        let keeping = Arc::clone(&keeping);
                        CleanupStep::Await(
                            x,
                            Box::new(move |_| {
                                keeping.lock().unwrap().push(begin(&conn, "b"));
                                conn.upgrade().unwrap().invalidate();
                                CleanupStep::Done(Ok(()))
                            }),
                        )
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 2), ["x", "a"], "iteration {iteration}");
                f.no_frame_after_close();
                assert_eq!(closing.join().unwrap(), Ok(()));
                for pending in std::mem::take(&mut *held.lock().unwrap()) {
                    assert_eq!(pending.wait().unwrap_err().code, "NATIVE_DISPOSED");
                }
            }
        }

        // Codex b10, recorded against the pin: callback A begins and awaits X; callback B
        // invalidates synchronously. X's reply cannot be handled between the two callbacks,
        // so the pin writes X and rejects it with NATIVE_DISPOSED.
        #[test]
        fn a_reply_is_not_handled_between_two_callbacks() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let outcome = Arc::new(Mutex::new(None));
                let conn = Arc::downgrade(&f.conn);
                let recorded = Arc::clone(&outcome);
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let recorded = Arc::clone(&recorded);
                        CleanupStep::Await(
                            begin(&conn, "x"),
                            Box::new(move |reply| {
                                *recorded.lock().unwrap() = Some(reply);
                                CleanupStep::Done(Ok(()))
                            }),
                        )
                    }))
                    .unwrap();
                let conn = Arc::downgrade(&f.conn);
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        conn.upgrade().unwrap().invalidate();
                        CleanupStep::Done(Ok(()))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 1), ["x"], "iteration {iteration}");
                assert_eq!(closing.join().unwrap(), Ok(()));
                let reply = outcome.lock().unwrap().take().unwrap();
                assert_eq!(
                    reply.unwrap_err().code,
                    "NATIVE_DISPOSED",
                    "iteration {iteration}"
                );
            }
        }

        // Codex b10, recorded against the pin: an ordinary request R is active and cleanup A
        // waits behind it; disposal cancels R and the callback invalidates at once. The pin
        // writes only R and its cancel frame; A never reaches the helper.
        #[test]
        fn a_cleanup_behind_a_cancelled_request_stays_off_the_wire_after_invalidation() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let never = CancelToken::new();
                let r = f.conn.submit_request("listApps", &Map::new(), &never, None);
                let first = f.frame();
                assert_eq!(first["method"], "listApps");
                let a = begin(&Arc::downgrade(&f.conn), "a");
                let conn = Arc::downgrade(&f.conn);
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        conn.upgrade().unwrap().invalidate();
                        CleanupStep::Done(Ok(()))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(f.frame(), json!({"type": "cancel", "id": first["id"]}));
                f.no_frame_after_close();
                assert_eq!(closing.join().unwrap(), Ok(()), "iteration {iteration}");
                assert_eq!(r.wait().unwrap_err().code, "NATIVE_DISPOSED");
                assert_eq!(a.wait().unwrap_err().code, "NATIVE_DISPOSED");
            }
        }

        // Codex b10, recorded against the pin: a gate settled on a worker that finished
        // before disposal is an already settled promise. Callback A awaits it and requests
        // A; callback B yields once and requests B. The pin writes A, B.
        #[test]
        fn a_gate_settled_before_disposal_continues_as_a_microtask() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let (settle, gate) = settlement();
                std::thread::spawn(move || settle.settle(Ok(Value::Null)))
                    .join()
                    .unwrap();
                let gate = Mutex::new(Some(gate));
                let conn = Arc::downgrade(&f.conn);
                let _a = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let conn = conn.clone();
                        CleanupStep::Await(
                            gate.lock().unwrap().take().unwrap(),
                            Box::new(move |_| CleanupStep::Await(begin(&conn, "a"), settle_step())),
                        )
                    }))
                    .unwrap();
                let conn = Arc::downgrade(&f.conn);
                let _b = f
                    .conn
                    .register_cleanup(Box::new(move |_| {
                        let conn = conn.clone();
                        CleanupStep::Then(Box::new(move || {
                            CleanupStep::Await(begin(&conn, "b"), settle_step())
                        }))
                    }))
                    .unwrap();
                let conn = Arc::clone(&f.conn);
                let closing = std::thread::spawn(move || conn.dispose());
                assert_eq!(answer(&f, 2), ["a", "b"], "iteration {iteration}");
                assert_eq!(closing.join().unwrap(), Ok(()));
            }
        }
    }
}
