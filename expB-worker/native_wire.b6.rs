//! The JSONL wire of `NativeClient` (`src/native-client.ts`): one Agent's
//! ordered connection to the native helper.
//!
//! [`NativeWire`] is the sans-IO core (request framing and limits, reply and
//! diagnostic parsing, the single active request, failure latching and the
//! bounded screenshot diagnostic buffer). [`NativeConnection`] drives it over
//! any byte stream pair with the original's deadlines: the operation timeout
//! sends `{"type":"cancel","id"}` and waits `graceMs` for the helper to
//! acknowledge before the connection is declared failed.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard, Weak};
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
    /// Cleanup requests waiting for admission, by arrival: they are admitted first come,
    /// first served (the pin's `while (this.active) await` continuations run in order).
    cleanup_queue: BTreeSet<u64>,
    next_queued: u64,
    /// Frames accepted by the writer queue, and frames the writer has written.
    frames_queued: u64,
    frames_written: u64,
    /// Closes the transport; taken by the first fatal failure.
    closer: Option<Box<dyn FnOnce() + Send>>,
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

/// How long disposal lets a callback run before it starts the next one, unless the
/// callback reaches a cleanup request (the pin's first `await`) or returns sooner. A
/// callback that blocks on anything else (the pin would yield there too) cannot hold the
/// later callbacks back for longer than this.
const CLEANUP_YIELD: Duration = Duration::from_millis(50);

thread_local! {
    /// Signals disposal that the callback on this thread has yielded: it reached its
    /// first cleanup request (and holds its place in the queue) or returned.
    static CLEANUP_YIELD_SIGNAL: RefCell<Option<mpsc::Sender<()>>> = const { RefCell::new(None) };
}

fn yield_cleanup() {
    if let Some(signal) = CLEANUP_YIELD_SIGNAL.with(|slot| slot.borrow_mut().take()) {
        let _ = signal.send(());
    }
}

/// A resource cleanup: `can_request` is false after a forced closure.
pub type CleanupFn = dyn Fn(bool) -> Result<(), NativeError> + Send + Sync;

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
    /// `NativeClient.fail`: latch, reject the active request and close the transport once.
    fn fail(&self, state: &mut State, error: NativeError) {
        if let Some(outcome) = state.wire.fail(error) {
            state.settle(outcome);
        }
        if let Some(close) = state.closer.take() {
            close();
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
    /// The writer queue; dropped once the transport has closed, which ends the writer
    /// thread (the pin destroys both streams when its transport wait settles).
    outgoing: Mutex<Option<mpsc::SyncSender<Outgoing>>>,
    deadlines: NativeDeadlines,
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
                cleanup_queue: BTreeSet::new(),
                next_queued: 0,
                frames_queued: 0,
                frames_written: 0,
                closer: Some(close),
                transport: TransportClose::Pending(wait_for_close),
            }),
            changed: Condvar::new(),
        });
        let reading = Arc::clone(&shared);
        std::thread::spawn(move || {
            let mut buffer = vec![0u8; 64 * 1024];
            loop {
                let read = reader.read(&mut buffer);
                let mut state = reading.state.lock().expect("connection lock");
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
        let (outgoing, frames) = mpsc::sync_channel::<Outgoing>(4);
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
                    let mut state = writing.state.lock().expect("connection lock");
                    writing.fail(&mut state, NativeError::new("NATIVE_IO", message));
                    break;
                }
                let mut state = writing.state.lock().expect("connection lock");
                state.frames_written += 1;
                writing.changed.notify_all();
            }
        });
        Self {
            shared,
            outgoing: Mutex::new(Some(outgoing)),
            deadlines,
        }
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
    /// registered cleanup (each with `can_request` = not failed; started in registration
    /// order), then invalidate and await the transport's closure. Every failure is kept;
    /// repeated calls share the first outcome.
    ///
    /// Registered cleanups must not call [`Self::request`] or [`Self::dispose`].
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
                        state = self.shared.changed.wait(state).expect("connection lock");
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
                        self.enqueue(&mut state, Outgoing::Cancel(NativeWire::cancel_frame(&id)));
                    }
                }
            }
            self.shared.changed.notify_all();
            std::mem::take(&mut state.cleanups)
        };
        // Callbacks start one at a time in registration order, as the pin invokes them;
        // the next starts once the previous yields (see [`CLEANUP_YIELD`]). `can_request`
        // is read when each callback starts.
        let mut running = Vec::with_capacity(cleanups.len());
        for (_, cleanup) in cleanups {
            let can_request = self.lock().wire.failure().is_none();
            let (signal, yielded) = mpsc::channel::<()>();
            running.push(std::thread::spawn(move || {
                CLEANUP_YIELD_SIGNAL.with(|slot| *slot.borrow_mut() = Some(signal));
                let outcome = cleanup(can_request);
                yield_cleanup();
                outcome
            }));
            // Signalled, timed out, or the thread ended (its sender dropped).
            let _ = yielded.recv_timeout(CLEANUP_YIELD);
        }
        let mut errors: Vec<NativeError> = Vec::new();
        for outcome in running {
            match outcome.join() {
                Ok(Ok(())) => {}
                Ok(Err(error)) => errors.push(error),
                Err(_) => errors.push(NativeError::new(
                    "NATIVE_CLEANUP",
                    "Resource cleanup panicked",
                )),
            }
        }
        {
            // The pin writes the cancel frame synchronously before closing; here the writer
            // thread is given until the grace deadline to put queued frames on the transport.
            let until = Instant::now() + self.deadlines.grace;
            let mut state = self.lock();
            while state.wire.failure().is_none() && state.frames_written < state.frames_queued {
                let now = Instant::now();
                if now >= until {
                    break;
                }
                state = self
                    .shared
                    .changed
                    .wait_timeout(state, until - now)
                    .expect("connection lock")
                    .0;
            }
        }
        self.invalidate();
        if let Err(error) = self.wait_for_transport_close() {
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
                    state = self.shared.changed.wait(state).expect("connection lock");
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
        self.shared.changed.notify_all();
        outcome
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

    /// `NativeClient.invalidate`: reject everything after this point and close the transport.
    pub fn invalidate(&self) {
        let mut state = self.lock();
        self.shared.fail(
            &mut state,
            NativeError::new("NATIVE_DISPOSED", "Helper disposed"),
        );
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.shared.state.lock().expect("connection lock")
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
            self.shared
                .fail(state, NativeError::new("NATIVE_IO", message));
        }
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
                state = self.shared.changed.wait(state).expect("connection lock");
            }
            let rejection = state.cleanup_settled[&ticket].clone();
            let waiters = state.cleanup_waiters.get_mut(&ticket).expect("registered");
            *waiters -= 1;
            if *waiters == 0 {
                state.cleanup_waiters.remove(&ticket);
                state.cleanup_settled.remove(&ticket);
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
        match self.send(state, RequestKind::Request, method, params, cancel, call_id) {
            // `if (this.disposed) return await this.rejectAfterCleanup(failure, this.dispose())`
            Err(failure) if self.disposed() => Self::reject_after_cleanup(failure, self.dispose()),
            outcome => outcome,
        }
    }

    /// `NativeClient.requestCleanup`: any failure invalidates the connection. The wait for
    /// the active operation and the admission share one lock, so concurrent cleanups queue
    /// instead of racing into `NATIVE_BUSY` (the pin's single-threaded `while (this.active)`).
    ///
    /// # Errors
    /// The cleanup failure, which is also latched.
    pub fn request_cleanup(
        &self,
        method: &str,
        params: &Map<String, Value>,
    ) -> Result<Value, NativeError> {
        let mut state = self.lock();
        state.next_queued += 1;
        let place = state.next_queued;
        state.cleanup_queue.insert(place);
        // A disposal callback has now yielded: its place in the queue is taken.
        yield_cleanup();
        // Dispatch only after any active operation settles (reply, cancellation or failure)
        // and every cleanup request queued earlier has been admitted.
        while state.active.is_some() || state.cleanup_queue.first() != Some(&place) {
            state = self.shared.changed.wait(state).expect("connection lock");
        }
        state.cleanup_queue.remove(&place);
        self.shared.changed.notify_all();
        let never = CancelToken::new();
        match self.send(state, RequestKind::Cleanup, method, params, &never, None) {
            Err(error) => {
                let mut state = self.lock();
                self.shared.fail(&mut state, error.clone());
                drop(state);
                Self::reject_after_cleanup(error, self.wait_for_transport_close())
            }
            outcome => outcome,
        }
    }

    fn send(
        &self,
        mut state: MutexGuard<'_, State>,
        kind: RequestKind,
        method: &str,
        params: &Map<String, Value>,
        cancel: &CancelToken,
        call_id: Option<&str>,
    ) -> Result<Value, NativeError> {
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
                    self.shared.fail(&mut state, failure);
                }
                return Err(error);
            }
        };
        let ticket = state.admit(kind);
        // Both deadlines are armed before their writes; a blocked writer cannot extend them.
        let mut deadline = Instant::now() + timeout;
        let _listener = cancel.register(&self.shared);
        self.enqueue(&mut state, Outgoing::Request(frame));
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
                    self.shared.fail(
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
                    self.shared.fail(&mut state, error);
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
            state = self
                .shared
                .changed
                .wait_timeout(state, wait)
                .expect("connection lock")
                .0;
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
        if let (true, Err(error)) = (method == "screenshot", &mut outcome) {
            let diagnostics = state.wire.screenshot_diagnostics();
            if !diagnostics.is_empty() {
                error
                    .message
                    .push_str(&format!("\nScreenshot diagnostics:\n{diagnostics}"));
            }
        }
        if let (RequestKind::Cleanup, Err(error)) = (kind, &outcome) {
            // `connectionFailure` keeps a NativeError as the latched failure.
            self.shared.fail(&mut state, error.clone());
        }
        outcome
    }
}

impl Drop for NativeConnection {
    fn drop(&mut self) {
        let mut state = self.lock();
        if let Some(close) = state.closer.take() {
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
                cleanup_queue: BTreeSet::new(),
                next_queued: 0,
                frames_queued: 0,
                frames_written: 0,
                closer: None,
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
                    Err(NativeError::new("INPUT_STUCK", "m"))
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
                    .register_cleanup(Box::new(|_| Ok(())))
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
                let local = NativeError {
                    code: "Error".into(),
                    message: "local resource cleanup failed".into(),
                };
                let _registered = f
                    .conn
                    .register_cleanup(Box::new(move |can_request| {
                        seen.lock().unwrap().push(can_request);
                        let original = conn.upgrade().unwrap().failure().unwrap();
                        Err(if additional {
                            combine_failures(original, local.clone())
                        } else {
                            original
                        })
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
                    assert_eq!(error.code, "AggregateError");
                    assert!(error.message.contains("Operation: NativeError: NATIVE_EOF"));
                    assert!(error.message.contains("local resource cleanup failed"));
                } else {
                    assert_eq!(error.code, "NATIVE_EOF");
                }
                assert_eq!(f.conn.dispose().unwrap_err(), error);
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
                        let outcome = conn
                            .upgrade()
                            .unwrap()
                            .request_cleanup("releaseHeldKeys", &params);
                        settled.lock().unwrap().push(run_id);
                        outcome.map(|_| ())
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
            let (signal, signalled) = (Mutex::new(signal), Mutex::new(signalled));
            let seen = Arc::clone(&started);
            let _a = f
                .conn
                .register_cleanup(Box::new(move |_| {
                    seen.lock().unwrap().push("a");
                    signalled
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5))
                        .map_err(|_| NativeError::new("DEADLOCK", "a was never resumed"))
                }))
                .unwrap();
            let seen = Arc::clone(&started);
            let conn = Arc::downgrade(&f.conn);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |_| {
                    seen.lock().unwrap().push("b");
                    let outcome = conn
                        .upgrade()
                        .unwrap()
                        .request_cleanup("releaseHeldKeys", &Map::new());
                    signal.lock().unwrap().send(()).unwrap();
                    outcome.map(|_| ())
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
                    Ok(())
                }))
                .unwrap();
            let seen = Arc::clone(&modes);
            let _b = f
                .conn
                .register_cleanup(Box::new(move |can_request| {
                    seen.lock().unwrap().push(can_request);
                    Ok(())
                }))
                .unwrap();
            assert_eq!(f.conn.dispose(), Ok(()));
            assert_eq!(*modes.lock().unwrap(), [true, false]);
        }
    }
}
