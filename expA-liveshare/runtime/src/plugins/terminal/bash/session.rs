//! `session.ts`: `LocalPtySession`, one persistent shell behind a PTY with send readiness detection (controlled
//! prompt marker, foreground stdin wait, inferred idle) and bounded retained output.
//!
//! As in the original, output also feeds a headless emulator (scrollback 0) whose replies to terminal queries are
//! written back into the PTY in order; readiness inspection waits for those writes ("protocol work"). Known
//! difference: the emulator answers device attributes, device status and cursor position reports only.
use super::sanitize::{TerminalSanitizer, CONTROLLED_PROMPT};
use super::ResolvedConfig;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::{TerminalForeground, TerminalHandle, TerminalSignal};
use crate::plugins::terminal::{
    BackendSession, ReadRequest, ReadResult, SendOperation, SendRequest, SendResult, SessionStatus, TerminalError,
    WaitReason,
};
use crate::plugins::terminal_controller::emulator::Terminal as Emulator;
use crate::plugins::terminal_controller::terminal::{abort_wait, Utf8Stream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Duration, Instant};

/// `utf8Tail`: the longest suffix of whole code points within `max_bytes`.
pub fn utf8_tail(text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text.to_string(), false);
    }
    let mut start = text.len();
    for (index, ch) in text.char_indices().rev() {
        if text.len() - index > max_bytes {
            break;
        }
        start = index;
        let _ = ch;
    }
    (text[start..].to_string(), true)
}

/// `BoundedTextBuffer`: the newest text within a UTF-8 byte bound (and, for scrollback, a line bound).
#[derive(Debug, Default)]
pub struct BoundedTextBuffer {
    text: String,
    start: usize,
    newlines: usize,
    dropped: bool,
    max_bytes: usize,
    max_lines: Option<usize>,
}

impl BoundedTextBuffer {
    pub fn new(max_bytes: usize, max_lines: Option<usize>) -> Self {
        Self {
            max_bytes,
            max_lines,
            ..Self::default()
        }
    }

    pub fn truncated(&self) -> bool {
        self.dropped
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.text.len()
    }

    pub fn append(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.newlines += text.bytes().filter(|b| *b == b'\n').count();
        self.text.push_str(text);
        while !self.is_empty()
            && (self.text.len() - self.start > self.max_bytes
                || self.max_lines.is_some_and(|max| self.newlines >= max))
        {
            let ch = self.text[self.start..].chars().next().unwrap();
            if ch == '\n' {
                self.newlines -= 1;
            }
            self.start += ch.len_utf8();
            self.dropped = true;
        }
        if self.start > 0 && self.start >= self.text.len() / 2 {
            self.text.drain(..self.start);
            self.start = 0;
        }
    }

    /// `consume()`: the retained text and its truncation, then empty.
    pub fn consume(&mut self) -> (String, bool) {
        let read = self.snapshot();
        self.text.clear();
        self.start = 0;
        self.newlines = 0;
        self.dropped = false;
        read
    }

    pub fn snapshot(&self) -> (String, bool) {
        (self.text[self.start..].to_string(), self.dropped)
    }
}

type Done = watch::Sender<Option<Result<SendResult, TerminalError>>>;

/// `LocalSendOperation`.
pub struct LocalSendOperation {
    output: Mutex<BoundedTextBuffer>,
    done: Done,
    finished: AtomicBool,
    cancel_requested: AtomicBool,
    initial: Mutex<(Option<i64>, bool)>,
    started_at: Instant,
    session: Weak<LocalPtySession>,
    me: Weak<LocalSendOperation>,
}

impl LocalSendOperation {
    fn settled(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    fn append(&self, text: &str) {
        if !self.settled() {
            self.output.lock().unwrap().append(text);
        }
    }

    fn settle(&self, reason: WaitReason, status: SessionStatus, inherited: bool) {
        if self.finished.swap(true, Ordering::SeqCst) {
            return;
        }
        let (viewport, truncated) = self.output.lock().unwrap().snapshot();
        self.done.send_replace(Some(Ok(SendResult {
            viewport,
            wait_reason: reason,
            session_status: status,
            truncated: truncated || inherited,
        })));
    }

    fn fail(&self, error: TerminalError) {
        if self.finished.swap(true, Ordering::SeqCst) {
            return;
        }
        self.done.send_replace(Some(Err(error)));
    }

    fn set_initial_foreground(&self, foreground: Option<TerminalForeground>) {
        *self.initial.lock().unwrap() = (
            foreground.map(|f| f.process_group_id),
            foreground.map(|f| f.input_waiting) != Some(true),
        );
    }

    fn accepts_stdin_wait(&self, pgid: i64, waiting: bool) -> bool {
        let mut initial = self.initial.lock().unwrap();
        if Some(pgid) != initial.0 {
            return waiting;
        }
        if !waiting {
            initial.1 = true;
        }
        waiting && initial.1
    }
}

impl SendOperation for LocalSendOperation {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, TerminalError>> {
        let mut done = self.done.subscribe();
        Box::pin(async move {
            match done.wait_for(Option::is_some).await {
                Ok(value) => value.clone().unwrap(),
                Err(_) => Err(TerminalError::error("PTY send was dropped")),
            }
        })
    }

    fn read_output(&self) -> (String, bool) {
        self.output.lock().unwrap().consume()
    }

    fn cancel(&self) -> bool {
        if self.settled() {
            return false;
        }
        self.cancel_requested.store(true, Ordering::SeqCst);
        if let (Some(session), Some(me)) = (self.session.upgrade(), self.me.upgrade()) {
            session.interrupt(&me);
        }
        true
    }
}

type Shared = watch::Receiver<Option<Result<(), TerminalError>>>;

struct State {
    motd: String,
    status: SessionStatus,
    active: Option<Arc<LocalSendOperation>>,
    active_timer: Option<JoinHandle<()>>,
    deadline_timer: Option<JoinHandle<()>>,
    active_abort: Option<JoinHandle<()>>,
    interrupting: Option<Arc<LocalSendOperation>>,
    active_write: Option<watch::Receiver<Option<bool>>>,
    polling_ready: Option<Arc<LocalSendOperation>>,
    polling: bool,
    prompt_seen: bool,
    prompt_text_seen: bool,
    prompt_tail: String,
    shell_pgid: Option<i64>,
    initializing: bool,
    last_output_at: Instant,
    closing: bool,
    close_promise: Option<Shared>,
    transport_failure: Option<TerminalError>,
    sanitizer: TerminalSanitizer,
    scrollback: BoundedTextBuffer,
    /// The headless emulator; `None` once closed (`closeEmulator`).
    emulator: Option<Emulator>,
}

fn same(a: &Option<Arc<LocalSendOperation>>, b: &Arc<LocalSendOperation>) -> bool {
    a.as_ref().is_some_and(|a| Arc::ptr_eq(a, b))
}

fn abort(handle: &mut Option<JoinHandle<()>>) {
    if let Some(handle) = handle.take() {
        handle.abort();
    }
}

/// `LocalPtySession`.
pub struct LocalPtySession {
    me: Weak<LocalPtySession>,
    terminal: Arc<dyn TerminalHandle>,
    config: ResolvedConfig,
    state: Mutex<State>,
    output_ended: watch::Sender<bool>,
    completion: watch::Sender<bool>,
    /// Replies waiting for or being written to the PTY (`pendingResponseWrites`), and replies issued so far.
    responses: mpsc::UnboundedSender<String>,
    pending_responses: watch::Sender<(usize, u64)>,
}

impl LocalPtySession {
    pub fn new(terminal: Arc<dyn TerminalHandle>, config: ResolvedConfig) -> Arc<Self> {
        let (responses, mut queued) = mpsc::unbounded_channel::<String>();
        let mut emulator = Emulator::new(config.cols as i64, config.rows as i64, 0);
        emulator.enable_replies();
        let session = Arc::new_cyclic(|me| Self {
            me: me.clone(),
            state: Mutex::new(State {
                motd: String::new(),
                status: SessionStatus::Running,
                active: None,
                active_timer: None,
                deadline_timer: None,
                active_abort: None,
                interrupting: None,
                active_write: None,
                polling_ready: None,
                polling: false,
                prompt_seen: false,
                prompt_text_seen: false,
                prompt_tail: String::new(),
                shell_pgid: None,
                initializing: false,
                last_output_at: Instant::now(),
                closing: false,
                close_promise: None,
                transport_failure: None,
                sanitizer: TerminalSanitizer::new(config.max_read_bytes as usize),
                scrollback: BoundedTextBuffer::new(
                    config.scrollback_max_bytes as usize,
                    Some(config.scrollback_lines as usize),
                ),
                emulator: Some(emulator),
            }),
            terminal,
            config,
            output_ended: watch::channel(false).0,
            completion: watch::channel(false).0,
            responses,
            pending_responses: watch::channel((0, 0)).0,
        });
        // The response lane: replies reach the PTY one after another, in the order the emulator produced them.
        let responder = Arc::downgrade(&session);
        tokio::spawn(async move {
            while let Some(reply) = queued.recv().await {
                let Some(session) = responder.upgrade() else {
                    break;
                };
                let result = session.terminal.write(reply).await;
                session.pending_responses.send_modify(|(pending, _)| *pending -= 1);
                session.release_settled_active();
                if let Err(error) = result {
                    let open = {
                        let state = session.state.lock().unwrap();
                        state.emulator.is_some() && !state.closing
                    };
                    if open {
                        session.on_transport_failure(TerminalError::error(error));
                    }
                }
            }
        });
        let pump = session.clone();
        tokio::spawn(async move { pump.pump().await });
        let watcher = session.clone();
        tokio::spawn(async move { watcher.watch_exit().await });
        session
    }

    pub fn set_motd(&self, motd: String) {
        self.state.lock().unwrap().motd = motd;
    }

    fn arc(&self) -> Arc<Self> {
        self.me.upgrade().expect("LocalPtySession is alive while called")
    }

    /// `initialize(signal)`: wait for the first readiness after spawn; its viewport becomes the motd.
    pub async fn initialize(&self, signal: Option<Signal>) -> Result<(), TerminalError> {
        self.state.lock().unwrap().initializing = true;
        let result = async {
            let operation = self.start_send(SendRequest {
                text: String::new(),
                submit: false,
                signal: signal.clone(),
            })?;
            let result = operation.done().await?;
            match result.wait_reason {
                WaitReason::SessionExit => Err(TerminalError::coded("PTY shell exited during startup", "STARTUP_EXITED")),
                WaitReason::Timeout => Err(TerminalError::coded(
                    "PTY shell did not reach readiness before startup timeout",
                    "STARTUP_TIMEOUT",
                )),
                _ => {
                    self.set_motd(result.viewport);
                    Ok(())
                }
            }
        }
        .await;
        self.state.lock().unwrap().initializing = false;
        match result {
            Err(_) if signal.as_ref().is_some_and(|signal| *signal.borrow()) => Err(abort_error()),
            other => other,
        }
    }

    fn start_send_op(&self, request: SendRequest) -> Result<Arc<LocalSendOperation>, TerminalError> {
        let mut state = self.state.lock().unwrap();
        if state.closing {
            return Err(TerminalError::coded("PTY session is closing", "SESSION_CLOSING"));
        }
        if matches!(state.status, SessionStatus::Exited { .. }) {
            return Err(TerminalError::coded("PTY session has exited", "SESSION_EXITED"));
        }
        if state.active.is_some() {
            let draining = if state.active_write.is_some() {
                " or draining provider write"
            } else if state.interrupting.is_some() {
                " or draining foreground interrupt"
            } else {
                ""
            };
            return Err(TerminalError::coded(
                format!("PTY session already has an active send{draining}"),
                "SEND_ACTIVE",
            ));
        }
        if request.signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(TerminalError::named_error("AbortError", "PTY send aborted before write"));
        }
        let operation = Arc::new_cyclic(|me| LocalSendOperation {
            output: Mutex::new(BoundedTextBuffer::new(self.config.max_read_bytes as usize, None)),
            done: watch::channel(None).0,
            finished: AtomicBool::new(false),
            cancel_requested: AtomicBool::new(false),
            initial: Mutex::new((None, true)),
            started_at: Instant::now(),
            session: self.me.clone(),
            me: me.clone(),
        });
        state.active = Some(operation.clone());
        Self::reset_readiness(&mut state);
        if let Some(mut signal) = request.signal.clone() {
            let target = operation.clone();
            state.active_abort = Some(tokio::spawn(async move {
                abort_wait(&mut signal).await;
                target.cancel();
            }));
        }
        let me = self.me.clone();
        let deadline_op = operation.clone();
        let timeout = Duration::from_millis(self.config.timeout_ms as u64);
        state.deadline_timer = Some(tokio::spawn(async move {
            sleep(timeout).await;
            if let Some(session) = me.upgrade() {
                let retain = {
                    let state = session.state.lock().unwrap();
                    if !same(&state.active, &deadline_op) {
                        return;
                    }
                    state.active_write.is_some() || same(&state.interrupting, &deadline_op)
                };
                let retain = retain || session.protocol_work_pending();
                session.settle_active(WaitReason::Timeout, retain);
            }
        }));
        drop(state);
        let session = self.arc();
        let op = operation.clone();
        tokio::spawn(async move { session.begin_send(op, request).await });
        Ok(operation)
    }

    fn protocol_work_pending(&self) -> bool {
        self.pending_responses.borrow().0 > 0
    }

    /// `drainTerminalProtocol`: wait until every queued reply was written.
    async fn drain_protocol(&self) {
        let mut pending = self.pending_responses.subscribe();
        let _ = pending.wait_for(|(count, _)| *count == 0).await;
    }

    /// `inspectForeground` with `inspectForegroundAfterProtocol`: retry while replies were issued or are pending.
    async fn inspect_after_protocol(&self) -> Result<Option<TerminalForeground>, String> {
        loop {
            if self.protocol_work_pending() {
                self.drain_protocol().await;
            }
            let issued = self.pending_responses.borrow().1;
            let foreground = self.terminal.inspect_foreground().await?;
            let now = *self.pending_responses.borrow();
            if now.1 == issued && now.0 == 0 {
                return Ok(foreground);
            }
        }
    }

    fn reset_readiness(state: &mut State) {
        state.last_output_at = Instant::now();
        state.prompt_seen = false;
        state.prompt_text_seen = false;
        state.prompt_tail.clear();
    }

    async fn begin_send(&self, operation: Arc<LocalSendOperation>, request: SendRequest) {
        let foreground = match self.inspect_after_protocol().await {
            Ok(foreground) => foreground,
            Err(error) => {
                if self.protocol_work_pending() {
                    self.drain_protocol().await;
                }
                if self.is_live(&operation) {
                    self.fail_active(TerminalError::error(error));
                }
                return;
            }
        };
        if !self.is_live(&operation) {
            return;
        }
        operation.set_initial_foreground(foreground);
        let input = format!("{}{}", request.text, if request.submit { "\r" } else { "" });
        if !input.is_empty() && !operation.cancel_requested.load(Ordering::SeqCst) {
            let (written, watched) = watch::channel(None);
            {
                let mut state = self.state.lock().unwrap();
                Self::reset_readiness(&mut state);
                state.active_write = Some(watched);
            }
            let result = self.terminal.write(input).await;
            written.send_replace(Some(result.is_ok()));
            self.state.lock().unwrap().active_write = None;
            if let Err(error) = result {
                let (active, closing) = {
                    let state = self.state.lock().unwrap();
                    (same(&state.active, &operation), state.closing)
                };
                if active && !closing {
                    if operation.settled() {
                        self.release_settled_active();
                    } else {
                        self.fail_active(TerminalError::error(error));
                    }
                }
                return;
            }
        }
        if operation.cancel_requested.load(Ordering::SeqCst) {
            return;
        }
        let (active, closing) = {
            let state = self.state.lock().unwrap();
            (same(&state.active, &operation), state.closing)
        };
        if active && operation.settled() {
            self.release_settled_active();
            return;
        }
        if active && !closing {
            self.state.lock().unwrap().polling_ready = Some(operation.clone());
            self.schedule_poll(&operation, self.config.poll_interval_ms);
        }
    }

    /// Still the active send, not closing and not being interrupted.
    fn is_live(&self, operation: &Arc<LocalSendOperation>) -> bool {
        let state = self.state.lock().unwrap();
        same(&state.active, operation) && !state.closing && !same(&state.interrupting, operation)
    }

    fn schedule_poll(&self, operation: &Arc<LocalSendOperation>, delay_ms: f64) {
        let mut state = self.state.lock().unwrap();
        if !same(&state.active, operation) || same(&state.interrupting, operation) || state.polling {
            return;
        }
        abort(&mut state.active_timer);
        let me = self.me.clone();
        let op = operation.clone();
        state.active_timer = Some(tokio::spawn(async move {
            sleep(Duration::from_millis(delay_ms.max(0.0) as u64)).await;
            if let Some(session) = me.upgrade() {
                session.state.lock().unwrap().active_timer = None;
                session.poll_readiness(op).await;
            }
        }));
    }

    async fn poll_readiness(&self, operation: Arc<LocalSendOperation>) {
        {
            let mut state = self.state.lock().unwrap();
            if !same(&state.active, &operation) || state.polling {
                return;
            }
            state.polling = true;
        }
        self.poll_once(&operation).await;
        let next = {
            let mut state = self.state.lock().unwrap();
            state.polling = false;
            match (&state.active, &state.polling_ready) {
                (Some(active), Some(ready)) if Arc::ptr_eq(active, ready) => Some(active.clone()),
                _ => None,
            }
        };
        if let Some(active) = next {
            self.schedule_poll(&active, self.config.poll_interval_ms);
        }
    }

    async fn poll_once(&self, operation: &Arc<LocalSendOperation>) {
        if matches!(self.state.lock().unwrap().status, SessionStatus::Exited { .. }) {
            self.settle_active(WaitReason::SessionExit, false);
            return;
        }
        let foreground = match self.inspect_after_protocol().await {
            Ok(foreground) => foreground,
            Err(error) => {
                if self.protocol_work_pending() {
                    self.drain_protocol().await;
                }
                if self.is_live(operation) {
                    self.fail_active(TerminalError::error(error));
                }
                return;
            }
        };
        if !self.is_live(operation) {
            return;
        }
        let config = &self.config;
        let reason = {
            let mut state = self.state.lock().unwrap();
            let now = Instant::now();
            let idle_for = now.saturating_duration_since(state.last_output_at).as_millis() as f64;
            if state.prompt_seen && foreground.is_some() && state.shell_pgid.is_none() {
                state.shell_pgid = foreground.map(|f| f.process_group_id);
            }
            let foreground_group = foreground.map(|f| f.process_group_id);
            if state.prompt_seen
                && state.prompt_text_seen
                && idle_for >= config.poll_interval_ms
                && foreground_group == state.shell_pgid
            {
                Some(WaitReason::StdinRead)
            } else {
                let elapsed = now.saturating_duration_since(operation.started_at).as_millis() as f64;
                let startup_has_output = !state.initializing || !state.scrollback.is_empty();
                let accepts = startup_has_output
                    && foreground.is_some_and(|f| operation.accepts_stdin_wait(f.process_group_id, f.input_waiting));
                if elapsed >= config.exact_probe_after_ms && accepts {
                    Some(WaitReason::StdinRead)
                } else {
                    let handoff = if state.prompt_seen { config.handoff_grace_ms } else { 0.0 };
                    let tail_pending = state.prompt_seen
                        && !state.prompt_text_seen
                        && CONTROLLED_PROMPT.starts_with(state.prompt_tail.as_str());
                    let tail_grace = if tail_pending { config.prompt_tail_grace_ms } else { 0.0 };
                    (startup_has_output && idle_for >= config.idle_silence_ms + handoff + tail_grace)
                        .then_some(WaitReason::InferredIdle)
                }
            }
        };
        if let Some(reason) = reason {
            self.settle_active(reason, false);
        }
    }

    fn settle_active(&self, reason: WaitReason, retain: bool) {
        let (operation, status, truncated) = {
            let mut state = self.state.lock().unwrap();
            let Some(operation) = state.active.clone() else {
                return;
            };
            let truncated = state.scrollback.truncated();
            if retain {
                Self::stop_polling(&mut state);
                abort(&mut state.active_abort);
            } else {
                Self::clear_active(&mut state);
            }
            (operation, state.status.clone(), truncated)
        };
        operation.settle(reason, status, truncated);
    }

    fn stop_polling(state: &mut State) {
        Self::stop_readiness(state);
        abort(&mut state.deadline_timer);
    }

    fn stop_readiness(state: &mut State) {
        abort(&mut state.active_timer);
        state.polling_ready = None;
    }

    fn clear_active(state: &mut State) {
        let operation = state.active.clone();
        Self::stop_polling(state);
        abort(&mut state.active_abort);
        if let Some(operation) = &operation {
            if same(&state.interrupting, operation) {
                state.interrupting = None;
            }
        }
        state.polling_ready = None;
        state.active = None;
    }

    fn fail_active(&self, error: TerminalError) {
        let operation = {
            let mut state = self.state.lock().unwrap();
            let Some(operation) = state.active.clone() else {
                return;
            };
            Self::clear_active(&mut state);
            operation
        };
        operation.fail(error);
    }

    fn release_settled_active(&self) {
        let mut state = self.state.lock().unwrap();
        let Some(operation) = state.active.clone() else {
            return;
        };
        if !operation.settled()
            || state.active_write.is_some()
            || same(&state.interrupting, &operation)
            || self.protocol_work_pending()
        {
            return;
        }
        Self::clear_active(&mut state);
    }

    fn interrupt(&self, operation: &Arc<LocalSendOperation>) {
        {
            let mut state = self.state.lock().unwrap();
            if !same(&state.active, operation) {
                return;
            }
            state.interrupting = Some(operation.clone());
            Self::stop_readiness(&mut state);
        }
        let session = self.arc();
        let op = operation.clone();
        tokio::spawn(async move { session.interrupt_once(op).await });
    }

    async fn interrupt_once(&self, operation: Arc<LocalSendOperation>) {
        let write = self.state.lock().unwrap().active_write.clone();
        let mut proceed = true;
        if let Some(mut write) = write {
            let ok = write.wait_for(Option::is_some).await.ok().and_then(|value| *value).unwrap_or(false);
            proceed = ok;
        }
        let signalled = if proceed {
            Some(self.terminal.signal_foreground(TerminalSignal::Int).await)
        } else {
            None
        };
        {
            let mut state = self.state.lock().unwrap();
            if same(&state.interrupting, &operation) {
                state.interrupting = None;
            }
        }
        match signalled {
            None => return,
            Some(Err(error)) => {
                let (active, closing) = {
                    let state = self.state.lock().unwrap();
                    (same(&state.active, &operation), state.closing)
                };
                if active && !closing {
                    self.on_transport_failure(TerminalError::error(error));
                }
                return;
            }
            Some(Ok(_)) => {}
        }
        let (active, closing) = {
            let state = self.state.lock().unwrap();
            (same(&state.active, &operation), state.closing)
        };
        if active && operation.settled() {
            self.release_settled_active();
        } else if active && !closing {
            self.state.lock().unwrap().polling_ready = Some(operation.clone());
            self.schedule_poll(&operation, 0.0);
        }
    }

    fn append_output(state: &mut State, text: &str) {
        if text.is_empty() {
            return;
        }
        state.last_output_at = Instant::now();
        state.scrollback.append(text);
        if let Some(active) = &state.active {
            active.append(text);
        }
    }

    fn on_data(&self, data: &str) {
        let mut state = self.state.lock().unwrap();
        // `queueEmulatorData`: the emulator sees the output first; its replies queue for the PTY.
        let replies = state
            .emulator
            .as_mut()
            .map(|emulator| {
                emulator.write(data);
                emulator.take_replies()
            })
            .unwrap_or_default();
        for reply in replies {
            self.pending_responses.send_modify(|(pending, issued)| {
                *pending += 1;
                *issued += 1;
            });
            if self.responses.send(reply).is_err() {
                self.pending_responses.send_modify(|(pending, _)| *pending -= 1);
            }
        }
        let sanitized = state.sanitizer.push(data);
        Self::append_output(&mut state, &sanitized.text);
        if sanitized.prompt {
            state.prompt_seen = true;
            state.prompt_tail.clear();
            state.last_output_at = Instant::now();
        }
        if let (true, Some(tail)) = (state.prompt_seen, sanitized.prompt_tail) {
            let limit = CONTROLLED_PROMPT.chars().count() + 1;
            let remaining = limit.saturating_sub(state.prompt_tail.chars().count());
            let taken: String = tail.chars().take(remaining).collect();
            state.prompt_tail.push_str(&taken);
            if tail.chars().count() > remaining {
                state.prompt_tail = format!("{CONTROLLED_PROMPT}\0");
            }
            state.prompt_text_seen = state.prompt_tail == CONTROLLED_PROMPT;
        }
    }

    async fn pump(self: Arc<Self>) {
        let mut decoder = Utf8Stream::default();
        let mut first = true;
        if let Some(mut output) = self.terminal.take_output() {
            while let Some(chunk) = output.recv().await {
                let mut data = decoder.decode(&chunk);
                // `new TextDecoder()` strips one leading byte-order mark.
                if first && !data.is_empty() {
                    first = false;
                    if let Some(rest) = data.strip_prefix('\u{feff}') {
                        data = rest.to_string();
                    }
                }
                self.on_data(&data);
            }
        }
        let tail = decoder.finish();
        self.on_data(&tail);
        {
            let mut state = self.state.lock().unwrap();
            let flushed = state.sanitizer.flush();
            Self::append_output(&mut state, &flushed);
            state.emulator = None;
        }
        self.output_ended.send_replace(true);
    }

    async fn watch_exit(self: Arc<Self>) {
        match self.terminal.done().await {
            Ok(outcome) => {
                let mut ended = self.output_ended.subscribe();
                let _ = ended.wait_for(|ended| *ended).await;
                let failed = {
                    let mut state = self.state.lock().unwrap();
                    if state.transport_failure.is_none() {
                        state.status = SessionStatus::Exited {
                            exit_code: outcome.exit_code,
                            signal: outcome.signal,
                        };
                        false
                    } else {
                        true
                    }
                };
                if !failed {
                    self.settle_active(WaitReason::SessionExit, false);
                }
            }
            Err(error) => self.on_transport_failure(TerminalError::error(error)),
        }
        self.completion.send_replace(true);
    }

    fn on_transport_failure(&self, error: TerminalError) {
        let failure = {
            let mut state = self.state.lock().unwrap();
            let failure = state.transport_failure.get_or_insert(error).clone();
            state.status = SessionStatus::Exited {
                exit_code: None,
                signal: None,
            };
            state.emulator = None;
            failure
        };
        self.fail_active(failure);
        let terminal = self.terminal.clone();
        tokio::spawn(async move {
            let _ = terminal.terminate().await;
        });
    }

    async fn close_once(&self, reason: String) -> Result<(), TerminalError> {
        {
            let mut state = self.state.lock().unwrap();
            Self::stop_polling(&mut state);
            state.emulator = None;
        }
        if let Err(error) = self.terminal.terminate().await {
            let mut failure = TerminalError::error(format!("PTY cleanup failed ({reason})"));
            failure.errors.push(TerminalError::error(error));
            return Err(failure);
        }
        self.settle_active(WaitReason::SessionExit, false);
        let mut completion = self.completion.subscribe();
        let _ = completion.wait_for(|done| *done).await;
        match self.state.lock().unwrap().transport_failure.clone() {
            Some(failure) => Err(failure),
            None => Ok(()),
        }
    }
}

fn abort_error() -> TerminalError {
    TerminalError::named_error("AbortError", "This operation was aborted")
}

fn safe_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value && value.abs() <= 9_007_199_254_740_991.0
}

impl BackendSession for LocalPtySession {
    fn motd(&self) -> String {
        self.state.lock().unwrap().motd.clone()
    }

    fn pid(&self) -> Option<i64> {
        Some(self.terminal.pid())
    }

    fn start_send(&self, request: SendRequest) -> Result<Arc<dyn SendOperation>, TerminalError> {
        self.start_send_op(request).map(|operation| operation as Arc<dyn SendOperation>)
    }

    fn read(&self, request: ReadRequest) -> Result<ReadResult, TerminalError> {
        let (text, truncated) = self.state.lock().unwrap().scrollback.snapshot();
        let lines: Vec<&str> = text.split('\n').collect();
        let total = if text.is_empty() { 0 } else { lines.len() };
        let offset = request.offset.unwrap_or(0.0);
        let count = request.count.unwrap_or(500.0);
        if !safe_integer(offset) || offset < 0.0 {
            return Err(TerminalError::error("PTY read offset must be a non-negative safe integer"));
        }
        if !safe_integer(count) || count <= 0.0 {
            return Err(TerminalError::error("PTY read count must be a positive safe integer"));
        }
        if offset >= total as f64 {
            return Ok(ReadResult {
                text: String::new(),
                total_lines: total as f64,
                line_begin: offset,
                line_end: offset,
                truncated,
            });
        }
        let end = total - offset as usize;
        let start = end.saturating_sub(count.min(total as f64) as usize);
        let requested = lines[start..end].join("\n");
        let (bounded, cut) = utf8_tail(&requested, self.config.max_read_bytes as usize);
        let returned = if bounded.is_empty() { 0 } else { bounded.split('\n').count() };
        Ok(ReadResult {
            text: bounded,
            total_lines: total as f64,
            line_begin: offset,
            line_end: offset + returned as f64,
            truncated: truncated || cut,
        })
    }

    fn signal(&self, signal: &str) -> BoxFuture<'static, Result<i64, TerminalError>> {
        if self.state.lock().unwrap().closing {
            return Box::pin(async { Err(TerminalError::coded("PTY session is closing", "SESSION_CLOSING")) });
        }
        let Some(signal) = TerminalSignal::parse(signal) else {
            let message = format!("unsupported terminal signal {signal}");
            return Box::pin(async move { Err(TerminalError::error(message)) });
        };
        let signalled = self.terminal.signal_foreground(signal);
        Box::pin(async move { signalled.await.map_err(TerminalError::error) })
    }

    fn status(&self) -> SessionStatus {
        self.state.lock().unwrap().status.clone()
    }

    fn close(&self, reason: &str) -> BoxFuture<'static, Result<(), TerminalError>> {
        let mut state = self.state.lock().unwrap();
        state.closing = true;
        if let Some(closing) = state.close_promise.clone() {
            return Box::pin(shared(closing));
        }
        let (tx, rx) = watch::channel(None);
        state.close_promise = Some(rx.clone());
        drop(state);
        let session = self.arc();
        let reason = reason.to_string();
        tokio::spawn(async move {
            let result = session.close_once(reason).await;
            if let Err(error) = &result {
                session.state.lock().unwrap().close_promise = None;
                session.fail_active(error.clone());
            }
            tx.send_replace(Some(result));
        });
        Box::pin(shared(rx))
    }
}

async fn shared(mut closing: Shared) -> Result<(), TerminalError> {
    match closing.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err(TerminalError::error("PTY close was dropped")),
    }
}
