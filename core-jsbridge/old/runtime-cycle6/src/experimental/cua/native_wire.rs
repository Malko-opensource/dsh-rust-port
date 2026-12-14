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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard, Weak};
use std::thread::ThreadId;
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

/// Caller cancellation (`AbortSignal`) for [`NativeConnection::request`].
#[derive(Clone, Default)]
pub struct CancelToken {
    inner: Arc<TokenInner>,
}

#[derive(Default)]
struct TokenInner {
    cancelled: AtomicBool,
    /// Connections waiting on this token, by registration key (the abort listeners).
    wakers: Mutex<(u64, Vec<(u64, Weak<Shared>)>)>,
}

/// One call's abort listener; removed when the call settles (`removeEventListener`).
struct Registration<'a> {
    token: &'a CancelToken,
    key: u64,
}

impl Drop for Registration<'_> {
    fn drop(&mut self) {
        let mut wakers = self.token.inner.wakers.lock().expect("token lock");
        wakers.1.retain(|(key, _)| *key != self.key);
    }
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::SeqCst)
    }

    /// Cancel and wake every connection waiting on this token.
    pub fn cancel(&self) {
        self.inner.cancelled.store(true, Ordering::SeqCst);
        let wakers = std::mem::take(&mut self.inner.wakers.lock().expect("token lock").1);
        for shared in wakers.iter().filter_map(|(_, shared)| shared.upgrade()) {
            let _guard = shared.state.lock().expect("connection lock");
            shared.changed.notify_all();
        }
    }

    fn register(&self, shared: &Arc<Shared>) -> Registration<'_> {
        let mut wakers = self.inner.wakers.lock().expect("token lock");
        wakers.0 += 1;
        let key = wakers.0;
        wakers.1.push((key, Arc::downgrade(shared)));
        Registration { token: self, key }
    }
}

/// Frames for the writer thread, tagged with the failure they report.
enum Outgoing {
    Request(Vec<u8>),
    Cancel(Vec<u8>),
}

struct State {
    wire: NativeWire,
    /// The admitted invocation owning the wire's active request: its ticket and kind.
    /// Every admission gets a fresh ticket, so a reused `call_id` cannot take or
    /// discard another invocation's reply (the pin's per-invocation completion).
    active: Option<(u64, RequestKind)>,
    next_ticket: u64,
    /// Settled outcomes by ticket, each taken only by its own caller.
    outcomes: HashMap<u64, WireOutcome>,
    /// Requests waiting behind a cleanup (`await this.active.outcome`), by cleanup ticket,
    /// and that cleanup's settlement (`None` resolved, `Some` its rejection).
    cleanup_waiters: HashMap<u64, usize>,
    cleanup_settled: HashMap<u64, Option<NativeError>>,
    /// Registered resource cleanups (`registerCleanup`), awaited by [`NativeConnection::dispose`].
    cleanups: Vec<(u64, Arc<CleanupFn>)>,
    next_cleanup: u64,
    disposal: Disposal,
    /// The active request ticket that disposal cancels (`this.active?.cancel?.()`).
    cancel_active: Option<u64>,
    /// The request ticket whose cancel frame has been queued (the pin's `interruption`
    /// guard), so disposal and the request's own interruption write it once.
    cancel_sent: Option<u64>,
    /// Begun cleanup requests, in order, for the connection's cleanup pump: each is
    /// admitted (if it was not already), awaited under its deadlines and settled by the
    /// pump, whoever waits on it (the pin's request coroutine runs on its own).
    pump_jobs: VecDeque<CleanupJob>,
    pump_running: bool,
    /// The pump holds a job whose settlement it has not delivered yet; a new cleanup
    /// request queues behind it (the pin's `while (this.active) await`).
    pump_holding: bool,
    /// Begun cleanup requests not yet admitted; a new one is written at once only when
    /// none is waiting ahead of it (the pin's `while (this.active) await` runs in order).
    unstarted_cleanups: usize,
    /// The thread that latched the failure (see [`drive_cleanups`]).
    failed_by: Option<std::thread::ThreadId>,
    /// Frames accepted by the writer queue, and frames the writer has written.
    frames_queued: u64,
    frames_written: u64,
    /// Closes the transport; taken by the first fatal failure.
    closer: Option<Box<dyn FnOnce() + Send>>,
    /// The closer taken by a failure, run once the lock is released ([`Locked`]).
    close_now: Option<Box<dyn FnOnce() + Send>>,
    /// `waitForTransportClose`: settles the transport closure once; later callers share it.
    transport: TransportClose,
}

/// Waits until the transport has closed (`handle.waitForClose()`): `Err` when the peer
/// did not settle cleanly (for the Windows pipe, `NATIVE_CLEANUP`).
pub type WaitForClose = Box<dyn FnOnce() -> Result<(), NativeError> + Send>;

enum TransportClose {
    Pending(WaitForClose),
    Running,
    Done(Result<(), NativeError>),
}

/// A resource cleanup: `can_request` is false after a forced closure. It returns its first
/// step without blocking, as the pin's async callback runs to its first `await`.
pub type CleanupFn = dyn Fn(bool) -> CleanupStep + Send + Sync;

/// One step of a cleanup callback, the synchronous stretch of an async function up to an
/// `await`. Disposal drives every callback's steps on one thread in the pin's microtask
/// order, so the order of native cleanup requests does not depend on thread timing.
pub enum CleanupStep {
    /// The callback settled.
    Done(Result<(), NativeError>),
    /// `await` of an already settled promise (`Promise.resolve().then(…)`): continue after
    /// every step that was queued before.
    Then(Box<dyn FnOnce() -> CleanupStep + Send>),
    /// `await` of a native request or other blocking settlement: continue with its outcome
    /// once it settles.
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
/// Receives the outcome and the thread that settled it.
type OnSettle = Box<dyn FnOnce(Outcome, ThreadId) + Send>;

enum CellState {
    Pending(Option<OnSettle>),
    /// The outcome and the thread that settled it: a settlement made elsewhere (a native
    /// reply, a blocking wait) stays an event for a later turn even when it is observed
    /// after the fact.
    Settled(Outcome, ThreadId),
    Taken,
}

/// A promise: settled once, observed by a blocking wait or by one settlement callback.
struct Cell {
    state: Mutex<CellState>,
    settled: Condvar,
}

impl Cell {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(CellState::Pending(None)),
            settled: Condvar::new(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, CellState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Settle once; a registered callback runs on the settling thread. Call it without
    /// holding another lock: the callback takes the disposal driver's queue lock.
    fn settle(&self, outcome: Outcome) {
        let origin = std::thread::current().id();
        let mut state = self.lock();
        match std::mem::replace(&mut *state, CellState::Taken) {
            CellState::Pending(Some(on_settle)) => {
                drop(state);
                on_settle(outcome, origin);
            }
            CellState::Pending(None) => {
                *state = CellState::Settled(outcome, origin);
                self.settled.notify_all();
            }
            settled => *state = settled,
        }
    }
}

/// A settlement in flight (a promise): a begun cleanup request, a [`settlement`]
/// resolved by other code, or any blocking wait. It settles whether or not it is
/// observed; dropping it only discards the outcome.
pub struct PendingCleanup(Arc<Cell>);

impl PendingCleanup {
    /// Run a blocking wait on its own thread and settle with its outcome.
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

    /// Block until it settles.
    ///
    /// # Errors
    /// Its failure.
    pub fn wait(self) -> Outcome {
        let mut state = self.0.lock();
        loop {
            match std::mem::replace(&mut *state, CellState::Taken) {
                CellState::Settled(outcome, _) => return outcome,
                pending => *state = pending,
            }
            state = self
                .0
                .settled
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// Call `on_settle` with the outcome and the settling thread: now, on this thread,
    /// when already settled, or later on the settling thread.
    fn on_settle(self, on_settle: OnSettle) {
        let mut state = self.0.lock();
        match std::mem::replace(&mut *state, CellState::Taken) {
            CellState::Settled(outcome, origin) => {
                drop(state);
                on_settle(outcome, origin);
            }
            CellState::Pending(_) => *state = CellState::Pending(Some(on_settle)),
            CellState::Taken => {}
        }
    }
}

/// Resolves the [`PendingCleanup`] of a [`settlement`] (the pin's promise resolvers).
pub struct Settle(Arc<Cell>);

impl Settle {
    /// Settle it. During disposal, settling on the driving thread queues the awaiting
    /// continuation right away, as resolving a promise queues its reaction.
    pub fn settle(self, outcome: Outcome) {
        self.0.settle(outcome);
    }
}

/// `Promise.withResolvers()` for cleanup steps.
pub fn settlement() -> (Settle, PendingCleanup) {
    let cell = Cell::new();
    (Settle(Arc::clone(&cell)), PendingCleanup(cell))
}

/// A begun cleanup request for the pump.
struct CleanupJob {
    method: String,
    params: Map<String, Value>,
    started: Option<Result<Started, NativeError>>,
    cell: Arc<Cell>,
}

/// An admitted request: the frame is queued and its deadline armed.
struct Started {
    id: String,
    ticket: u64,
    kind: RequestKind,
    timeout: Duration,
    deadline: Instant,
    screenshot: bool,
}

enum Disposal {
    Open,
    Running,
    Done(Result<(), NativeError>),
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

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    /// The writer queue; dropped once the transport has closed, which ends the writer
    /// thread (the pin destroys both streams when its transport wait settles).
    outgoing: Mutex<Option<mpsc::SyncSender<Outgoing>>>,
    deadlines: NativeDeadlines,
    /// The running disposal's driver (see [`drive_cleanups`]); the pump delivers
    /// settlements only between its turns.
    driver: Mutex<Option<Arc<Driver>>>,
}

/// The connection lock. A failure's transport closer runs after the lock is released (on
/// drop, or before a wait), so the closer may settle what other threads wait on without
/// a lock cycle.
struct Locked<'a> {
    shared: &'a Shared,
    guard: Option<MutexGuard<'a, State>>,
}

impl std::ops::Deref for Locked<'_> {
    type Target = State;
    fn deref(&self) -> &State {
        self.guard.as_ref().expect("connection lock held")
    }
}

impl std::ops::DerefMut for Locked<'_> {
    fn deref_mut(&mut self) -> &mut State {
        self.guard.as_mut().expect("connection lock held")
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        let close = self.guard.as_mut().and_then(|state| state.close_now.take());
        drop(self.guard.take());
        if let Some(close) = close {
            close();
        }
    }
}

impl Locked<'_> {
    /// Wait for a change. A pending closer runs first instead (a spurious wakeup for the
    /// caller, which re-checks its condition).
    fn wait(self) -> Self {
        self.wait_for(None)
    }

    fn wait_timeout(self, timeout: Duration) -> Self {
        self.wait_for(Some(timeout))
    }

    fn wait_for(mut self, timeout: Option<Duration>) -> Self {
        let shared = self.shared;
        if self.close_now.is_some() {
            drop(self);
            return shared.lock();
        }
        let guard = self.guard.take().expect("connection lock held");
        let guard = match timeout {
            None => shared.changed.wait(guard).expect("connection lock"),
            Some(timeout) => {
                shared
                    .changed
                    .wait_timeout(guard, timeout)
                    .expect("connection lock")
                    .0
            }
        };
        Locked {
            shared,
            guard: Some(guard),
        }
    }
}

impl State {
    /// Admit one invocation as the owner of the request the wire just began.
    fn admit(&mut self, kind: RequestKind) -> u64 {
        self.next_ticket += 1;
        self.active = Some((self.next_ticket, kind));
        self.next_ticket
    }

    /// Deliver the active request's outcome to the invocation that owns it.
    fn settle(&mut self, outcome: WireOutcome) {
        let Some((ticket, kind)) = self.active.take() else {
            return;
        };
        if kind == RequestKind::Cleanup && self.cleanup_waiters.contains_key(&ticket) {
            let rejection = match &outcome {
                WireOutcome::Rejected { error, .. } => Some(error.clone()),
                WireOutcome::Resolved { .. } => None,
            };
            self.cleanup_settled.insert(ticket, rejection);
        }
        self.outcomes.insert(ticket, outcome);
    }
}

impl Shared {
    /// `NativeClient.fail`: latch, reject the active request and close the transport once
    /// (after the lock is released).
    fn fail(&self, state: &mut State, error: NativeError) {
        // The wire may have latched the failure itself (a refused frame); the thread that
        // reports it first latched it.
        if state.failed_by.is_none() {
            state.failed_by = Some(std::thread::current().id());
        }
        if let Some(outcome) = state.wire.fail(error) {
            state.settle(outcome);
        }
        // Closed once the caller releases the lock (see [`Locked`]).
        if let Some(close) = state.closer.take() {
            state.close_now = Some(close);
        }
        self.changed.notify_all();
    }
}

/// One Agent's ordered connection (`NativeClient`): the reader parses and
/// bounds replies on receipt, a writer thread keeps blocked writes from
/// holding the caller past its deadlines, and the first fatal failure closes
/// the transport.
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
        let (outgoing, frames) = mpsc::sync_channel::<Outgoing>(4);
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                wire: NativeWire::new(max_request_bytes, max_response_bytes),
                active: None,
                next_ticket: 0,
                outcomes: HashMap::new(),
                cleanup_waiters: HashMap::new(),
                cleanup_settled: HashMap::new(),
                cleanups: Vec::new(),
                next_cleanup: 0,
                disposal: Disposal::Open,
                cancel_active: None,
                cancel_sent: None,
                pump_jobs: VecDeque::new(),
                pump_running: false,
                pump_holding: false,
                unstarted_cleanups: 0,
                failed_by: None,
                frames_queued: 0,
                frames_written: 0,
                closer: Some(close),
                close_now: None,
                transport: TransportClose::Pending(wait_for_close),
            }),
            changed: Condvar::new(),
            outgoing: Mutex::new(Some(outgoing)),
            deadlines,
            driver: Mutex::new(None),
        });
        let reading = Arc::clone(&shared);
        std::thread::spawn(move || {
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                let read = reader.read(&mut buffer);
                let mut state = reading.lock();
                if state.wire.failure().is_some() {
                    break;
                }
                match read {
                    Ok(0) => {
                        reading.fail(
                            &mut state,
                            NativeError::new(
                                "NATIVE_EOF",
                                "Native connection ended; acquire fresh application handles",
                            ),
                        );
                        break;
                    }
                    Ok(count) => {
                        for outcome in state.wire.receive(&buffer[..count]) {
                            state.settle(outcome);
                        }
                        if let Some(failure) = state.wire.failure().cloned() {
                            reading.fail(&mut state, failure);
                            break;
                        }
                        reading.changed.notify_all();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        reading.fail(
                            &mut state,
                            NativeError::new(
                                "NATIVE_IO",
                                &format!("Native connection failed: {error}"),
                            ),
                        );
                        break;
                    }
                }
            }
        });
        let writing = Arc::clone(&shared);
        std::thread::spawn(move || {
            for frame in frames {
                let (bytes, message) = match &frame {
                    Outgoing::Request(bytes) => (bytes, "Writing a helper request failed"),
                    Outgoing::Cancel(bytes) => (bytes, "Sending native cancellation failed"),
                };
                if writer
                    .write_all(bytes)
                    .and_then(|()| writer.flush())
                    .is_err()
                {
                    let mut state = writing.lock();
                    writing.fail(&mut state, NativeError::new("NATIVE_IO", message));
                    break;
                }
                let mut state = writing.lock();
                state.frames_written += 1;
                writing.changed.notify_all();
            }
        });
        Self { shared }
    }

    /// The latched failure, if any.
    pub fn failure(&self) -> Option<NativeError> {
        self.lock().wire.failure().cloned()
    }

    /// `NativeClient.disposed` (failed, invalidated, or disposing).
    pub fn disposed(&self) -> bool {
        let state = self.lock();
        state.wire.failure().is_some() || !matches!(state.disposal, Disposal::Open)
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
        let mut state = self.lock();
        if state.wire.failure().is_some() || !matches!(state.disposal, Disposal::Open) {
            return Err(NativeError::new(
                "NATIVE_CLOSED",
                "Cannot register cleanup on a closing helper",
            ));
        }
        state.next_cleanup += 1;
        let key = state.next_cleanup;
        state.cleanups.push((key, Arc::from(cleanup)));
        let shared = Arc::downgrade(&self.shared);
        Ok(Box::new(move || {
            if let Some(shared) = shared.upgrade() {
                let mut state = shared.state.lock().expect("connection lock");
                state.cleanups.retain(|(registered, _)| *registered != key);
            }
        }))
    }

    /// `NativeClient.dispose`: queue the active request's cancel frame, settle every
    /// registered cleanup, then invalidate and await the transport's closure. Every
    /// failure is kept; repeated calls share the first outcome.
    ///
    /// Callbacks are driven on this thread in the pin's order: each callback's first step
    /// runs in registration order (reading `can_request` as it starts), a
    /// [`CleanupStep::Then`] continues after every step queued before it, and an
    /// [`CleanupStep::Await`] continues once its settlement arrives and the queued steps
    /// have run. A cleanup request begun in a step takes its place in the request queue
    /// within that step, so the wire order follows the pin's microtask order.
    ///
    /// Registered cleanups must not call [`Self::request`] or [`Self::dispose`], and a step
    /// must not block on a cleanup request ([`PendingCleanup::wait`],
    /// [`Self::request_cleanup`]): it returns [`CleanupStep::Await`] instead, as the pin's
    /// callback awaits. Replies are delivered only between the driver's turns.
    ///
    /// # Errors
    /// The cleanup or transport failure, or an `AggregateError` combining several.
    pub fn dispose(&self) -> Result<(), NativeError> {
        let cleanups = {
            let mut state = self.lock();
            loop {
                match &state.disposal {
                    Disposal::Done(outcome) => return outcome.clone(),
                    Disposal::Running => {
                        state = state.wait();
                    }
                    Disposal::Open => break,
                }
            }
            state.disposal = Disposal::Running;
            // `this.active?.cancel?.()`: the cancel frame is queued before anything else.
            if let Some((ticket, RequestKind::Request)) = state.active {
                state.cancel_active = Some(ticket);
                if state.cancel_sent != Some(ticket) {
                    if let Some(id) = state.wire.active_id().map(str::to_owned) {
                        state.cancel_sent = Some(ticket);
                        self.shared
                            .enqueue(&mut state, Outgoing::Cancel(NativeWire::cancel_frame(&id)));
                    }
                }
            }
            self.shared.changed.notify_all();
            std::mem::take(&mut state.cleanups)
        };
        let mut errors = drive_cleanups(&self.shared, cleanups);
        {
            // The pin writes the cancel frame synchronously before closing; here the writer
            // thread is given until the grace deadline to put queued frames on the transport.
            let until = Instant::now() + self.shared.deadlines.grace;
            let mut state = self.lock();
            while state.wire.failure().is_none() && state.frames_written < state.frames_queued {
                let now = Instant::now();
                if now >= until {
                    break;
                }
                state = state.wait_timeout(until - now);
            }
        }
        self.invalidate();
        if let Err(error) = self.shared.wait_for_transport_close() {
            errors.push(error);
        }
        // The pin's `Set` keeps each raised error once. The connection's latched failure
        // is the one object several callbacks rethrow (their requests reject with it), so
        // copies of it count once; every other failure is kept.
        let latched = self.failure();
        let mut seen_latched = false;
        errors.retain(|error| {
            if Some(error) != latched.as_ref() {
                return true;
            }
            !std::mem::replace(&mut seen_latched, true)
        });
        let outcome = match errors.into_iter().reduce(combine_failures) {
            Some(error) => Err(error),
            None => Ok(()),
        };
        self.lock().disposal = Disposal::Done(outcome.clone());
        self.shared.changed.notify_all();
        outcome
    }

    /// `NativeClient.invalidate`: reject everything after this point and close the transport.
    pub fn invalidate(&self) {
        let mut state = self.lock();
        self.shared.fail(
            &mut state,
            NativeError::new("NATIVE_DISPOSED", "Helper disposed"),
        );
    }

    fn lock(&self) -> Locked<'_> {
        self.shared.lock()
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
        let mut state = self.lock();
        // `while (!signal.aborted && this.active?.kind === 'cleanup') await this.active.outcome`
        while !cancel.is_cancelled() {
            let Some((ticket, RequestKind::Cleanup)) = state.active else {
                break;
            };
            *state.cleanup_waiters.entry(ticket).or_insert(0) += 1;
            while !state.cleanup_settled.contains_key(&ticket) {
                state = state.wait();
            }
            let rejection = state.cleanup_settled[&ticket].clone();
            let waiters = state.cleanup_waiters.get_mut(&ticket).expect("registered");
            *waiters -= 1;
            if *waiters == 0 {
                state.cleanup_waiters.remove(&ticket);
                state.cleanup_settled.remove(&ticket);
                // The pump lets every direct waiter go ahead of a queued cleanup.
                self.shared.changed.notify_all();
            }
            if let Some(error) = rejection {
                return Err(error);
            }
        }
        if cancel.is_cancelled() {
            return Err(NativeError::new(
                "NATIVE_CANCELLED",
                "Operation was cancelled before dispatch",
            ));
        }
        if state.wire.failure().is_some() || !matches!(state.disposal, Disposal::Open) {
            drop(state);
            self.dispose()?;
            return Err(NativeError::new(
                "NATIVE_CLOSED",
                "Helper is closed; acquire fresh application handles",
            ));
        }
        // Admission happens under the same lock as the checks above.
        let outcome =
            match self
                .shared
                .start(&mut state, RequestKind::Request, method, params, call_id)
            {
                Ok(started) => self.shared.finish(state, started, cancel),
                Err(error) => {
                    drop(state);
                    Err(error)
                }
            };
        match outcome {
            // `if (this.disposed) return await this.rejectAfterCleanup(failure, this.dispose())`
            Err(failure) if self.disposed() => reject_after_cleanup(failure, self.dispose()),
            outcome => outcome,
        }
    }

    /// `NativeClient.requestCleanup`: any failure invalidates the connection. Callers
    /// are admitted first come, first served once the active operation settles (the pin's
    /// `while (this.active) await`), so concurrent cleanups queue instead of racing into
    /// `NATIVE_BUSY`.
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
        Shared::begin_cleanup(&self.shared, method, params)
    }
}

type Next = Box<dyn FnOnce() -> CleanupStep + Send>;

enum Task {
    Start(Arc<CleanupFn>),
    Next(Next),
}

#[derive(Default)]
struct Queues {
    /// Microtasks: callback starts, `Then` continuations, and `Await` continuations
    /// settled on the driver.
    ready: VecDeque<(usize, Task)>,
    /// Settlements made on other threads (events), in settlement order.
    arrivals: VecDeque<(usize, Task)>,
    awaiting: usize,
    /// A task is running.
    busy: bool,
    done: bool,
}

/// The disposal driver: its queues and its thread.
struct Driver {
    queues: Mutex<Queues>,
    changed: Condvar,
    thread: ThreadId,
}

impl Driver {
    fn lock(&self) -> MutexGuard<'_, Queues> {
        self.queues
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Block until no task runs or is queued: the pin's event loop takes the next event
    /// only once the microtask queue has drained.
    fn wait_idle(&self) {
        let mut queues = self.lock();
        while !queues.done
            && (queues.busy || !queues.ready.is_empty() || !queues.arrivals.is_empty())
        {
            queues = self
                .changed
                .wait(queues)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// Drive the callbacks' steps (see [`NativeConnection::dispose`]) and collect failures in
/// registration order.
///
/// The ready queue holds microtasks: callback starts, `Then` continuations, and `Await`
/// continuations settled on this thread. A settlement made on another thread (a native
/// reply, a blocking wait) is an event: it is queued in settlement order, also when the
/// await registers after it settled, and taken only when the ready queue is empty. Within
/// one such turn, `can_request` ignores failures latched by other threads since the turn
/// began, as an I/O event cannot run between queued microtasks in the pin. The cleanup
/// pump delivers its settlements only while this driver is idle (see [`Shared::pump`]).
///
/// No lock is held while another is taken: the queue lock is released before the
/// connection lock, and settlements run without either.
fn drive_cleanups(shared: &Arc<Shared>, cleanups: Vec<(u64, Arc<CleanupFn>)>) -> Vec<NativeError> {
    let panicked = || NativeError::new("NATIVE_CLEANUP", "Resource cleanup panicked");
    let driver = Arc::new(Driver {
        queues: Mutex::new(Queues::default()),
        changed: Condvar::new(),
        thread: std::thread::current().id(),
    });
    let mut outcomes: Vec<Option<Result<(), NativeError>>> = vec![None; cleanups.len()];
    {
        let mut queues = driver.lock();
        for (index, (_, cleanup)) in cleanups.into_iter().enumerate() {
            queues.ready.push_back((index, Task::Start(cleanup)));
        }
    }
    *shared
        .driver
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::clone(&driver));
    let mut turn_failed = shared.lock().wire.failure().is_some();
    loop {
        let (index, task, event) = {
            let mut queues = driver.lock();
            loop {
                if let Some((index, task)) = queues.ready.pop_front() {
                    queues.busy = true;
                    break (index, task, false);
                }
                if let Some((index, task)) = queues.arrivals.pop_front() {
                    queues.busy = true;
                    break (index, task, true);
                }
                if queues.awaiting == 0 {
                    queues.done = true;
                    driver.changed.notify_all();
                    drop(queues);
                    *shared
                        .driver
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                    return outcomes
                        .into_iter()
                        .filter_map(|outcome| outcome.and_then(Result::err))
                        .collect();
                }
                queues = driver
                    .changed
                    .wait(queues)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        if event {
            // A new event-loop turn.
            turn_failed = shared.lock().wire.failure().is_some();
        }
        let run = || match task {
            Task::Start(cleanup) => {
                // `cleanup(this.failure === undefined)`, read as the callback starts.
                let state = shared.lock();
                let failed = turn_failed
                    || (state.wire.failure().is_some() && state.failed_by == Some(driver.thread));
                drop(state);
                cleanup(!failed)
            }
            Task::Next(next) => next(),
        };
        let step = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run))
            .unwrap_or_else(|_| CleanupStep::Done(Err(panicked())));
        match step {
            CleanupStep::Done(outcome) => outcomes[index] = Some(outcome),
            CleanupStep::Then(next) => driver.lock().ready.push_back((index, Task::Next(next))),
            CleanupStep::Await(pending, next) => {
                driver.lock().awaiting += 1;
                let resuming = Arc::clone(&driver);
                pending.on_settle(Box::new(move |outcome, origin| {
                    let resume: Next = Box::new(move || next(outcome));
                    let mut queues = resuming.lock();
                    queues.awaiting -= 1;
                    if origin == resuming.thread {
                        queues.ready.push_back((index, Task::Next(resume)));
                    } else {
                        queues.arrivals.push_back((index, Task::Next(resume)));
                    }
                    resuming.changed.notify_all();
                }));
            }
        }
        driver.lock().busy = false;
        driver.changed.notify_all();
    }
}

/// `rejectAfterCleanup`: settle `cleanup`, keeping the operation's failure first.
fn reject_after_cleanup(
    original: NativeError,
    cleanup: Result<(), NativeError>,
) -> Result<Value, NativeError> {
    Err(match cleanup {
        Ok(()) => original,
        Err(error) => combine_failures(original, error),
    })
}

impl Shared {
    fn lock(&self) -> Locked<'_> {
        Locked {
            shared: self,
            guard: Some(self.state.lock().expect("connection lock")),
        }
    }

    /// `waitForTransportClose`: await the channel's closure once; later callers share
    /// its outcome.
    fn wait_for_transport_close(&self) -> Result<(), NativeError> {
        let mut state = self.lock();
        let wait = loop {
            match std::mem::replace(&mut state.transport, TransportClose::Running) {
                TransportClose::Pending(wait) => break wait,
                TransportClose::Done(outcome) => {
                    state.transport = TransportClose::Done(outcome.clone());
                    return outcome;
                }
                TransportClose::Running => {
                    state = state.wait();
                }
            }
        };
        drop(state);
        let outcome = wait();
        drop(
            self.outgoing
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take(),
        );
        self.lock().transport = TransportClose::Done(outcome.clone());
        self.changed.notify_all();
        outcome
    }

    fn enqueue(&self, state: &mut State, frame: Outgoing) {
        let message = match frame {
            Outgoing::Request(_) => "Writing a helper request failed",
            Outgoing::Cancel(_) => "Sending native cancellation failed",
        };
        let queued = self
            .outgoing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .is_some_and(|outgoing| outgoing.try_send(frame).is_ok());
        if queued {
            state.frames_queued += 1;
        } else {
            self.fail(state, NativeError::new("NATIVE_IO", message));
        }
    }

    fn begin_cleanup(
        this: &Arc<Self>,
        method: &str,
        params: &Map<String, Value>,
    ) -> PendingCleanup {
        let mut state = this.lock();
        let started =
            if state.active.is_none() && state.unstarted_cleanups == 0 && !state.pump_holding {
                Some(this.start(&mut state, RequestKind::Cleanup, method, params, None))
            } else {
                state.unstarted_cleanups += 1;
                None
            };
        let cell = Cell::new();
        state.pump_jobs.push_back(CleanupJob {
            method: method.to_owned(),
            params: params.clone(),
            started,
            cell: Arc::clone(&cell),
        });
        if !state.pump_running {
            state.pump_running = true;
            let shared = Arc::clone(this);
            std::thread::spawn(move || shared.pump());
        }
        PendingCleanup(cell)
    }

    /// The cleanup pump: admit, await and settle begun cleanup requests in order, so a
    /// request progresses (and its deadline holds) whoever waits on it, and settlements
    /// arrive in wire order.
    ///
    /// A settlement is an I/O event of the pin: it is delivered only while disposal's
    /// driver is idle, and the next one waits until the driver has run what it queued.
    /// Before delivering it, the reactions the pin runs ahead of the awaiting caller's
    /// continuation happen: requests awaiting the outcome directly go first, then the next
    /// queued cleanup request is written (it awaits the outcome through `.catch()`).
    fn pump(self: Arc<Self>) {
        loop {
            let mut state = self.lock();
            let Some(mut job) = state.pump_jobs.pop_front() else {
                state.pump_running = false;
                return;
            };
            state.pump_holding = true;
            let started = match job.started.take() {
                Some(started) => started,
                None => {
                    // Dispatch only after any active operation settles.
                    while state.active.is_some() {
                        state = state.wait();
                    }
                    state.unstarted_cleanups -= 1;
                    self.changed.notify_all();
                    self.start(
                        &mut state,
                        RequestKind::Cleanup,
                        &job.method,
                        &job.params,
                        None,
                    )
                }
            };
            let ticket = started.as_ref().ok().map(|started| started.ticket);
            let outcome = match started {
                Ok(started) => self.finish(state, started, &CancelToken::new()),
                Err(error) => {
                    drop(state);
                    Err(error)
                }
            };
            let outcome = match outcome {
                Err(error) => {
                    let mut state = self.lock();
                    self.fail(&mut state, error.clone());
                    drop(state);
                    reject_after_cleanup(error, self.wait_for_transport_close())
                }
                outcome => outcome,
            };
            self.wait_idle();
            {
                let mut state = self.lock();
                if let Some(ticket) = ticket {
                    while state.cleanup_waiters.contains_key(&ticket) {
                        state = state.wait();
                    }
                }
                if state.active.is_none() {
                    if let Some(mut next) = state.pump_jobs.pop_front() {
                        if next.started.is_none() {
                            state.unstarted_cleanups -= 1;
                            next.started = Some(self.start(
                                &mut state,
                                RequestKind::Cleanup,
                                &next.method,
                                &next.params,
                                None,
                            ));
                        }
                        state.pump_jobs.push_front(next);
                    }
                }
                state.pump_holding = false;
                self.changed.notify_all();
            }
            job.cell.settle(outcome);
            self.wait_idle();
        }
    }

    /// Wait until disposal's driver, if one runs, is idle.
    fn wait_idle(&self) {
        let driver = self
            .driver
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        if let Some(driver) = driver {
            driver.wait_idle();
        }
    }

    /// Admit a request: frame it, take the wire, arm its deadline and queue the frame.
    fn start(
        &self,
        state: &mut State,
        kind: RequestKind,
        method: &str,
        params: &Map<String, Value>,
        call_id: Option<&str>,
    ) -> Result<Started, NativeError> {
        let id = call_id.map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned);
        let timeout = if method == "screenshot" {
            self.deadlines
                .timeout
                .min(self.deadlines.screenshot_timeout)
        } else {
            self.deadlines.timeout
        };
        let frame = match state.wire.begin(kind, &id, method, params) {
            Ok(frame) => frame,
            Err(error) => {
                if let Some(failure) = state.wire.failure().cloned() {
                    self.fail(state, failure);
                }
                return Err(error);
            }
        };
        let ticket = state.admit(kind);
        // Both deadlines are armed before their writes; a blocked writer cannot extend them.
        let deadline = Instant::now() + timeout;
        self.enqueue(state, Outgoing::Request(frame));
        Ok(Started {
            id,
            ticket,
            kind,
            timeout,
            deadline,
            screenshot: method == "screenshot",
        })
    }

    /// Wait for an admitted request's outcome under its deadlines.
    fn finish(
        self: &Arc<Self>,
        mut state: Locked<'_>,
        started: Started,
        cancel: &CancelToken,
    ) -> Result<Value, NativeError> {
        let Started {
            id,
            ticket,
            kind,
            timeout,
            mut deadline,
            screenshot,
        } = started;
        let _listener = cancel.register(self);
        let mut interruption: Option<NativeError> = None;
        let outcome = loop {
            if let Some(outcome) = state.outcomes.remove(&ticket) {
                break outcome;
            }
            let interrupt = if kind == RequestKind::Request
                && interruption.is_none()
                && (cancel.is_cancelled() || state.cancel_active == Some(ticket))
            {
                Some(NativeError::new(
                    "NATIVE_CANCELLED",
                    "Operation cancelled; inspect fresh state before retrying input",
                ))
            } else if Instant::now() >= deadline {
                if interruption.is_some() {
                    self.fail(
                        &mut state,
                        NativeError::new(
                            "NATIVE_CLEANUP",
                            "Native operation did not acknowledge cancellation; acquire fresh application handles",
                        ),
                    );
                    continue;
                }
                Some(NativeError::new(
                    "NATIVE_TIMEOUT",
                    &format!("Operation exceeded {}ms", timeout.as_millis()),
                ))
            } else {
                None
            };
            if let Some(error) = interrupt {
                if kind == RequestKind::Cleanup {
                    self.fail(&mut state, error);
                    continue;
                }
                interruption = Some(error);
                deadline = Instant::now() + self.deadlines.grace;
                if state.cancel_sent != Some(ticket) {
                    state.cancel_sent = Some(ticket);
                    self.enqueue(&mut state, Outgoing::Cancel(NativeWire::cancel_frame(&id)));
                }
                continue;
            }
            let wait = deadline.saturating_duration_since(Instant::now());
            state = state.wait_timeout(wait);
        };
        if interruption.is_none() && state.cancel_active == Some(ticket) {
            // Disposal interrupted this request before its outcome was taken.
            interruption = Some(NativeError::new(
                "NATIVE_CANCELLED",
                "Operation cancelled; inspect fresh state before retrying input",
            ));
        }
        let failure = state.wire.failure().cloned();
        let mut outcome = match outcome {
            // `throwIfFailed` after the reply, then the interruption.
            WireOutcome::Resolved { result, .. } => match (failure, interruption) {
                (Some(failure), _) => Err(failure),
                (None, Some(interruption)) => Err(interruption),
                (None, None) => Ok(result),
            },
            WireOutcome::Rejected { error, .. } => match (failure, interruption) {
                (None, Some(interruption)) => Err(interruption),
                (Some(failure), _) => Err(failure),
                (None, None) => Err(error),
            },
        };
        if let (true, Err(error)) = (screenshot, &mut outcome) {
            let diagnostics = state.wire.screenshot_diagnostics();
            if !diagnostics.is_empty() {
                error
                    .message
                    .push_str(&format!("\nScreenshot diagnostics:\n{diagnostics}"));
            }
        }
        if let (RequestKind::Cleanup, Err(error)) = (kind, &outcome) {
            // `connectionFailure` keeps a NativeError as the latched failure.
            self.fail(&mut state, error.clone());
        }
        outcome
    }
}

impl Drop for NativeConnection {
    fn drop(&mut self) {
        let close = self.lock().closer.take();
        if let Some(close) = close {
            close();
        }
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
        use std::sync::atomic::AtomicUsize;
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

        // Codex b3: every admission owns its completion, so a reused call id cannot take or
        // discard an earlier invocation's undelivered reply.
        #[test]
        fn a_reused_call_id_keeps_each_invocations_reply() {
            let mut state = State {
                wire: NativeWire::new(1024, 1024),
                active: None,
                next_ticket: 0,
                outcomes: HashMap::new(),
                cleanup_waiters: HashMap::new(),
                cleanup_settled: HashMap::new(),
                cleanups: Vec::new(),
                next_cleanup: 0,
                disposal: Disposal::Open,
                cancel_active: None,
                cancel_sent: None,
                pump_jobs: VecDeque::new(),
                pump_running: false,
                pump_holding: false,
                unstarted_cleanups: 0,
                failed_by: None,
                frames_queued: 0,
                frames_written: 0,
                closer: None,
                close_now: None,
                transport: TransportClose::Done(Ok(())),
            };
            let admit = |state: &mut State| {
                state
                    .wire
                    .begin(RequestKind::Request, "same", "listApps", &Map::new())
                    .unwrap();
                state.admit(RequestKind::Request)
            };
            let first = admit(&mut state);
            for outcome in state
                .wire
                .receive(b"{\"id\":\"same\",\"result\":\"first\"}\n")
            {
                state.settle(outcome);
            }
            let second = admit(&mut state);
            for outcome in state
                .wire
                .receive(b"{\"id\":\"same\",\"result\":\"second\"}\n")
            {
                state.settle(outcome);
            }
            let result = |outcome: Option<WireOutcome>| match outcome {
                Some(WireOutcome::Resolved { result, .. }) => result,
                other => panic!("{other:?}"),
            };
            assert_eq!(result(state.outcomes.remove(&first)), "first");
            assert_eq!(result(state.outcomes.remove(&second)), "second");
        }

        // native-client.ts:273/313: disposal cancels the active request, awaits every
        // registered cleanup and returns its failure; registration then refuses.
        #[test]
        fn dispose_settles_cleanups_and_collects_their_failure() {
            let f = fixture(60_000, 1000, 1024);
            let never = CancelToken::new();
            let active = f.request("listApps", &never);
            let active_id = f.frame()["id"].clone();
            let calls = Arc::new(Mutex::new(Vec::new()));
            let seen = Arc::clone(&calls);
            let (release, released) = mpsc::channel::<()>();
            let released = Mutex::new(released);
            let _registered = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    released.lock().unwrap().recv().unwrap();
                    CleanupStep::Done(Err(NativeError::new("INPUT_STUCK", "m")))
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
            f.reply(json!({"id": active_id, "result": []}));
            std::thread::sleep(Duration::from_millis(30));
            assert!(
                !active.is_finished(),
                "the cancelled request joins the disposal"
            );
            release.send(()).unwrap();
            assert_eq!(disposing.join().unwrap().unwrap_err().code, "INPUT_STUCK");
            let joined = active.join().unwrap().unwrap_err();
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

        // Codex b8: a helper refusal delivered while a turn's callbacks are starting does
        // not change `can_request` for a callback already queued in that turn.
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
                    let until = Instant::now() + Duration::from_secs(5);
                    while conn.upgrade().unwrap().failure().is_none() && Instant::now() < until {
                        std::thread::sleep(Duration::from_millis(2));
                    }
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
            finished
                .recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|_| {
                    let driver = f.conn.shared.driver.lock().unwrap().clone();
                    let queues = driver.map(|driver| {
                        let queues = driver.lock();
                        (queues.awaiting, queues.ready.len(), queues.arrivals.len(), queues.busy)
                    });
                    panic!(
                        "disposal did not finish: closes {}, failure {:?}, driver (awaiting, ready, arrivals, busy) {queues:?}",
                        f.closes.load(Ordering::SeqCst),
                        f.conn.failure(),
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
                        std::thread::sleep(Duration::from_millis(3));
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
                        std::thread::sleep(Duration::from_millis(2));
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
                                // The driver is descheduled before it invalidates.
                                std::thread::sleep(Duration::from_millis(3));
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

        // Codex b9, recorded against the pin: with cleanup X active, cleanup A queued and
        // then an ordinary request waiting, the pin writes X, the request, A: the request
        // awaits X's outcome directly, A through `.catch()`, one turn later.
        #[test]
        fn a_waiting_request_goes_ahead_of_a_queued_cleanup() {
            for iteration in 0..200 {
                let f = fixture(60_000, 1000, 1024);
                let conn = Arc::clone(&f.conn);
                let x = std::thread::spawn(move || {
                    let mut params = Map::new();
                    params.insert("runId".into(), json!("x"));
                    conn.request_cleanup("releaseHeldKeys", &params)
                });
                let first = f.frame();
                assert_eq!(first["params"]["runId"], "x");
                let a = begin(&Arc::downgrade(&f.conn), "a");
                let request = f.request("listApps", &CancelToken::new());
                while f.conn.lock().cleanup_waiters.is_empty() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                f.reply(json!({"id": first["id"], "result": []}));
                let second = f.frame();
                assert_eq!(second["method"], "listApps", "iteration {iteration}");
                f.reply(json!({"id": second["id"], "result": "apps"}));
                let third = f.frame();
                assert_eq!(third["params"]["runId"], "a", "iteration {iteration}");
                f.reply(json!({"id": third["id"], "result": []}));
                assert!(x.join().unwrap().is_ok());
                assert_eq!(request.join().unwrap(), Ok(json!("apps")));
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
    }
}
