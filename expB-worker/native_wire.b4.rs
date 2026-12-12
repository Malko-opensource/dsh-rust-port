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
    /// Closes the transport; taken by the first fatal failure.
    closer: Option<Box<dyn FnOnce() + Send>>,
}

/// A resource cleanup: `can_request` is false after a forced closure.
pub type CleanupFn = dyn Fn(bool) -> Result<(), NativeError> + Send + Sync;

enum Disposal {
    Open,
    Running,
    Done(Result<(), NativeError>),
}

/// `combineFailures`: one failure, or an `AggregateError` naming both.
fn combine_failures(original: NativeError, cleanup: NativeError) -> NativeError {
    if original == cleanup {
        return original;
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
    outgoing: mpsc::SyncSender<Outgoing>,
    deadlines: NativeDeadlines,
}

impl NativeConnection {
    /// Attach the reader at construction, as the original subscribes to stdout.
    /// `close` must unblock both streams (for sockets, `shutdown(Both)`).
    pub fn new<R, W>(
        mut reader: R,
        mut writer: W,
        close: Box<dyn FnOnce() + Send>,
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
                closer: Some(close),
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
            }
        });
        Self {
            shared,
            outgoing,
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

    /// `NativeClient.dispose`: cancel the active request, settle every registered cleanup
    /// (each with `can_request` = not failed), then invalidate and close the transport.
    /// Cleanup failures are collected; repeated calls share the first outcome.
    ///
    /// # Errors
    /// The cleanup failure, or an `AggregateError` combining several.
    pub fn dispose(&self) -> Result<(), NativeError> {
        let (cleanups, can_request) = {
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
            if let Some((ticket, RequestKind::Request)) = state.active {
                state.cancel_active = Some(ticket);
            }
            self.shared.changed.notify_all();
            let cleanups: Vec<Arc<CleanupFn>> = std::mem::take(&mut state.cleanups)
                .into_iter()
                .map(|(_, cleanup)| cleanup)
                .collect();
            (cleanups, state.wire.failure().is_none())
        };
        let running: Vec<_> = cleanups
            .into_iter()
            .map(|cleanup| std::thread::spawn(move || cleanup(can_request)))
            .collect();
        let mut errors: Vec<NativeError> = Vec::new();
        for outcome in running {
            let failure = match outcome.join() {
                Ok(Ok(())) => None,
                Ok(Err(error)) => Some(error),
                Err(_) => Some(NativeError::new(
                    "NATIVE_CLEANUP",
                    "Resource cleanup panicked",
                )),
            };
            if let Some(error) = failure.filter(|error| !errors.contains(error)) {
                errors.push(error);
            }
        }
        self.invalidate();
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

    fn lock(&self) -> MutexGuard<'_, State> {
        self.shared.state.lock().expect("connection lock")
    }

    fn enqueue(&self, state: &mut State, frame: Outgoing) {
        let message = match frame {
            Outgoing::Request(_) => "Writing a helper request failed",
            Outgoing::Cancel(_) => "Sending native cancellation failed",
        };
        if self.outgoing.try_send(frame).is_err() {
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
            return Err(NativeError::new(
                "NATIVE_CLOSED",
                "Helper is closed; acquire fresh application handles",
            ));
        }
        // Admission happens under the same lock as the checks above.
        self.send(state, RequestKind::Request, method, params, cancel, call_id)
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
        // Dispatch only after any active operation settles (reply, cancellation or failure).
        while state.active.is_some() {
            state = self.shared.changed.wait(state).expect("connection lock");
        }
        let never = CancelToken::new();
        let outcome = self.send(state, RequestKind::Cleanup, method, params, &never, None);
        if let Err(error) = &outcome {
            let mut state = self.lock();
            self.shared.fail(&mut state, error.clone());
        }
        outcome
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
                self.enqueue(&mut state, Outgoing::Cancel(NativeWire::cancel_frame(&id)));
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
        }

        fn fixture(timeout_ms: u64, grace_ms: u64, max_response: usize) -> Fixture {
            let (agent, helper) = UnixStream::pair().unwrap();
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
                closer: None,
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
            assert_eq!(active.join().unwrap().unwrap_err().code, "NATIVE_CANCELLED");
            release.send(()).unwrap();
            assert_eq!(disposing.join().unwrap().unwrap_err().code, "INPUT_STUCK");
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
    }
}
