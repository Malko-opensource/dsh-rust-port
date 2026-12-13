//! `terminal.ts`: `BrowserTerminal`, one PTY, a bounded terminal emulator and its detachable browser followers. The
//! process lifetime is independent of follower and component lifetimes.
//!
//! The original's promise chain `operations` is kept as a FIFO of completion latches taken when an operation is
//! enqueued, so operations run in call order exactly as `this.operations.then(operation)` does. Every task runs on the
//! runtime thread; the PTY output arrives through the provider's channel.
use super::agent::AgentTerminalError;
use super::emulator::Terminal;
use super::retention::{Activity, ActivityState as RetentionState, Hold, RetentionPolicy, TerminalRetention};
use super::screen::{cursor_line_start, last_content_row, page_lines, render_lines};
use super::stream::{FollowerReader, TerminalFollower};
use super::types::{
    Refusal, RemoteFailure, TerminalFrame, TerminalInput, TerminalParty, TerminalScreenPage, TerminalScreenRequest,
    TerminalState, UplinkWindow, WebTerminalInfo,
};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::{
    ActivityState, TerminalForeground, TerminalHandle, TerminalSignal,
};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{mpsc, watch};

/// Removes files the launch created once the process has ended; it must not fail.
pub type Release = Arc<dyn Fn() -> BoxFuture<'static, ()> + Send + Sync>;
type Listener = Arc<dyn Fn() + Send + Sync>;

/// Why a terminal operation failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalFailure {
    Remote(RemoteFailure),
    Agent(AgentTerminalError),
    /// A plain `Error` (message only).
    Error(String),
}

impl TerminalFailure {
    pub fn message(&self) -> String {
        match self {
            Self::Remote(failure) => failure.message().to_string(),
            Self::Agent(error) => error.message.clone(),
            Self::Error(message) => message.clone(),
        }
    }
}

impl From<String> for TerminalFailure {
    fn from(message: String) -> Self {
        Self::Error(message)
    }
}

/// The input limits validated at the Remote boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputLimits {
    pub max_input_bytes: f64,
    pub max_cols: f64,
    pub max_rows: f64,
}

pub const ABORTED: &str = "This operation was aborted";

fn safe_integer(value: f64) -> bool {
    super::config::safe_integer(value)
}

/// A cross-call completion latch for the operation chain.
type Latch = watch::Receiver<bool>;

/// Resolves when `signal` aborts; never when its sender is gone without aborting.
pub async fn abort_wait(signal: &mut Signal) {
    if signal.wait_for(|aborted| *aborted).await.is_err() {
        std::future::pending::<()>().await;
    }
}

async fn after(mut latch: Latch) {
    let _ = latch.wait_for(|done| *done).await;
}

type Shared = watch::Receiver<Option<Result<(), String>>>;

async fn settled(mut shared: Shared) -> Result<(), String> {
    match shared.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err("terminal cleanup was dropped".into()),
    }
}

struct State {
    info: WebTerminalInfo,
    screen: Terminal,
    followers: Vec<Arc<TerminalFollower>>,
    sequence: u64,
    exited: bool,
    closing: Option<Shared>,
    screen_disposed: bool,
    retention: Option<TerminalRetention>,
    controller: Option<Arc<TerminalFollower>>,
    state_listener: Option<Listener>,
    tail: Latch,
}

/// `BrowserTerminal`.
pub struct BrowserTerminal {
    me: Weak<BrowserTerminal>,
    handle: Arc<dyn TerminalHandle>,
    max_buffered_bytes: usize,
    release: Option<Release>,
    state: Mutex<State>,
    changes: watch::Sender<u64>,
    drained: watch::Sender<bool>,
}

/// `TerminalScreenMark`.
pub struct ScreenMark {
    terminal: Arc<BrowserTerminal>,
    alternate: bool,
    marker: Option<u64>,
}

/// One rendered mark read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedLines {
    pub lines: Vec<String>,
    pub truncated: bool,
}

impl ScreenMark {
    /// `lines()`: rows from the marked logical line, or the whole buffer after a buffer change or a trimmed mark.
    pub fn lines(&self) -> Result<MarkedLines, AgentTerminalError> {
        let state = self.terminal.state.lock().unwrap();
        if state.screen_disposed {
            return Err(AgentTerminalError::unavailable());
        }
        let active = state.screen.active();
        let end = last_content_row(&active) + 1;
        let Some(marker) = self.marker.filter(|_| active.is_alternate() == self.alternate) else {
            return Ok(MarkedLines {
                lines: render_lines(&active, 0, end),
                truncated: false,
            });
        };
        let (line, disposed) = state.screen.marker(marker);
        if disposed {
            return Ok(MarkedLines {
                lines: render_lines(&active, 0, end),
                truncated: true,
            });
        }
        Ok(MarkedLines {
            lines: render_lines(&active, line, end),
            truncated: false,
        })
    }

    pub fn dispose(&self) {
        if let Some(marker) = self.marker {
            let mut state = self.terminal.state.lock().unwrap();
            if !state.screen_disposed {
                state.screen.dispose_marker(marker);
            }
        }
    }
}

/// Streaming `TextDecoder('utf-8', { ignoreBOM: true })`.
#[derive(Default)]
pub struct Utf8Stream {
    pending: Vec<u8>,
}

impl Utf8Stream {
    /// `decode(chunk, { stream: true })`.
    pub fn decode(&mut self, chunk: &[u8]) -> String {
        self.pending.extend_from_slice(chunk);
        let mut out = String::new();
        let mut rest: &[u8] = &self.pending;
        loop {
            match std::str::from_utf8(rest) {
                Ok(text) => {
                    out.push_str(text);
                    rest = &[];
                    break;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    out.push_str(std::str::from_utf8(&rest[..valid]).unwrap());
                    match error.error_len() {
                        Some(len) => {
                            out.push('\u{FFFD}');
                            rest = &rest[valid + len..];
                        }
                        None => {
                            rest = &rest[valid..];
                            break;
                        }
                    }
                }
            }
        }
        self.pending = rest.to_vec();
        out
    }

    /// `decode()`: flush an incomplete tail as U+FFFD.
    pub fn finish(&mut self) -> String {
        if self.pending.is_empty() {
            String::new()
        } else {
            self.pending.clear();
            "\u{FFFD}".into()
        }
    }
}

impl BrowserTerminal {
    /// `new BrowserTerminal(handle, info, scrollback, maxBufferedBytes, release)`; starts consuming output.
    pub fn new(
        handle: Arc<dyn TerminalHandle>,
        info: WebTerminalInfo,
        scrollback: f64,
        max_buffered_bytes: f64,
        release: Option<Release>,
    ) -> Arc<Self> {
        let screen = Terminal::new(info.cols as i64, info.rows as i64, scrollback as i64);
        let terminal = Arc::new_cyclic(|me| Self {
            me: me.clone(),
            handle,
            max_buffered_bytes: max_buffered_bytes as usize,
            release,
            state: Mutex::new(State {
                info,
                screen,
                followers: Vec::new(),
                sequence: 0,
                exited: false,
                closing: None,
                screen_disposed: false,
                retention: None,
                controller: None,
                state_listener: None,
                tail: watch::channel(true).1,
            }),
            changes: watch::channel(0).0,
            drained: watch::channel(false).0,
        });
        let consumer = terminal.clone();
        tokio::spawn(async move { consumer.consume().await });
        terminal
    }

    fn arc(&self) -> Arc<Self> {
        self.me.upgrade().expect("BrowserTerminal is alive while called")
    }

    pub fn info(&self) -> WebTerminalInfo {
        self.state.lock().unwrap().info.clone()
    }

    /// Top-level terminal process id reported by the provider.
    pub fn pid(&self) -> i64 {
        self.handle.pid()
    }

    /// Advances after each applied output chunk and each published state change.
    pub fn revision(&self) -> u64 {
        *self.changes.borrow()
    }

    /// Whether closing released the screen; reads and marks then fail.
    pub fn screen_released(&self) -> bool {
        self.state.lock().unwrap().screen_disposed
    }

    /// Run `operation` after every earlier enqueued operation settled.
    fn enqueue<T: Send + 'static>(
        &self,
        operation: impl FnOnce(Arc<Self>) -> BoxFuture<'static, T> + Send + 'static,
    ) -> BoxFuture<'static, T> {
        let (done, latch) = watch::channel(false);
        let previous = std::mem::replace(&mut self.state.lock().unwrap().tail, latch);
        let me = self.arc();
        Box::pin(async move {
            after(previous).await;
            let value = operation(me).await;
            let _ = done.send(true);
            value
        })
    }

    /// Start monitoring after this allocation is committed to its Session owner.
    pub fn monitor(
        &self,
        policy: RetentionPolicy,
        closing: Arc<dyn Fn() + Send + Sync>,
        closed: Arc<dyn Fn() + Send + Sync>,
        failed: Arc<dyn Fn(String) + Send + Sync>,
    ) {
        let inspect_handle = self.handle.clone();
        let me = self.me.clone();
        let retention = TerminalRetention::new(
            policy,
            Arc::new(move || -> BoxFuture<'static, Result<Activity, String>> {
                let handle = inspect_handle.clone();
                Box::pin(async move { handle.inspect_activity().await.map(retention_activity) })
            }),
            Arc::new(move || -> BoxFuture<'static, Result<(), String>> {
                let me = me.clone();
                let closing = closing.clone();
                let closed = closed.clone();
                Box::pin(async move {
                    let Some(me) = me.upgrade() else {
                        return Ok(());
                    };
                    closing();
                    me.close_process().await?;
                    closed();
                    Ok(())
                })
            }),
            failed,
        );
        self.state.lock().unwrap().retention = Some(retention);
    }

    /// Retain this committed process independently of output attachment.
    pub fn retain(&self, signal: Signal) -> Result<Hold, String> {
        match &self.state.lock().unwrap().retention {
            Some(retention) => Ok(retention.retain(signal)),
            None => Err("Terminal has not been committed".into()),
        }
    }

    fn writable(state: &State, follower: &Arc<TerminalFollower>) -> bool {
        !state.exited
            && state.closing.is_none()
            && state.info.state == TerminalState::Running
            && state
                .controller
                .as_ref()
                .is_some_and(|controller| Arc::ptr_eq(controller, follower))
    }

    fn broadcast_state(&self) {
        let listener = {
            let state = self.state.lock().unwrap();
            for follower in &state.followers {
                follower.push(TerminalFrame::State {
                    info: state.info.clone(),
                    writable: Self::writable(&state, follower),
                });
            }
            state.state_listener.clone()
        };
        self.advance();
        if let Some(listener) = listener {
            listener();
        }
    }

    /// Set the one listener that reports published state changes to the owner's roster.
    pub fn set_state_listener(&self, listener: Arc<dyn Fn() + Send + Sync>) {
        self.state.lock().unwrap().state_listener = Some(listener);
    }

    fn advance(&self) {
        self.changes.send_modify(|changes| *changes += 1);
    }

    /// Wait until output or state changes after a known revision.
    pub async fn changed(&self, after: u64, mut signal: Signal) -> Result<u64, String> {
        let mut changes = self.changes.subscribe();
        loop {
            if *signal.borrow() {
                return Err(ABORTED.into());
            }
            let current = *changes.borrow_and_update();
            if current > after {
                return Ok(current);
            }
            tokio::select! {
                _ = changes.changed() => {}
                _ = abort_wait(&mut signal) => {}
            }
        }
    }

    /// Observe shell lifecycle without interpreting output.
    pub async fn inspect_activity(&self) -> Result<ActivityState, String> {
        Ok(self.handle.inspect_activity().await?.state)
    }

    /// Attach with exclusive input control; older attachments keep receiving output.
    pub async fn attach(
        &self,
        input: mpsc::Receiver<TerminalInput>,
        limits: InputLimits,
        signal: Signal,
        input_window: Option<UplinkWindow>,
    ) -> Result<Attachment, TerminalFailure> {
        if *signal.borrow() {
            return Err(TerminalFailure::Error(ABORTED.into()));
        }
        let follower = TerminalFollower::new(self.max_buffered_bytes);
        let joined = follower.clone();
        let baseline_signal = signal.clone();
        let baseline = self
            .enqueue(move |me| {
                Box::pin(async move {
                    if *baseline_signal.borrow() {
                        return Err(TerminalFailure::Error(ABORTED.into()));
                    }
                    me.state.lock().unwrap().controller = Some(joined.clone());
                    me.broadcast_state();
                    let mut state = me.state.lock().unwrap();
                    let snapshot = TerminalFrame::Snapshot {
                        sequence: state.sequence,
                        screen: state.screen.serialize(),
                        info: state.info.clone(),
                        writable: Self::writable(&state, &joined),
                        input_window,
                    };
                    state.followers.push(joined);
                    Ok(snapshot)
                })
            })
            .await?;
        let me = self.arc();
        let pump = follower.clone();
        let input_signal = signal.clone();
        let (detached, detach) = watch::channel(false);
        // The pump runs to completion: detaching only interrupts a pending uplink read (`uplink.return()`), so an
        // input command already applying finishes, as the original's attachment cleanup awaits the pump.
        tokio::spawn(async move {
            if let Err(error) = me.consume_input(input, &pump, limits, input_signal, detach).await {
                pump.fail(error.message());
            }
        });
        Ok(Attachment {
            terminal: self.arc(),
            reader: follower.read(signal),
            follower,
            baseline: Some(baseline),
            detached,
        })
    }

    async fn consume_input(
        &self,
        mut input: mpsc::Receiver<TerminalInput>,
        follower: &Arc<TerminalFollower>,
        limits: InputLimits,
        signal: Signal,
        mut detach: watch::Receiver<bool>,
    ) -> Result<(), TerminalFailure> {
        let mut sequence = 0u64;
        loop {
            let next = tokio::select! {
                next = input.recv() => next,
                _ = detach.wait_for(|detached| *detached) => None,
            };
            let Some(command) = next else {
                return Ok(());
            };
            if *signal.borrow() || !follower.active() {
                return Ok(());
            }
            let claimed = match &command {
                TerminalInput::Write { sequence, .. } | TerminalInput::Resize { sequence, .. } => *sequence,
            };
            sequence += 1;
            if !safe_integer(claimed) || claimed != sequence as f64 {
                return Err(TerminalFailure::Error("Terminal input sequence has a gap".into()));
            }
            let target = follower.clone();
            let command_signal = signal.clone();
            let result = self
                .enqueue(move |me| Box::pin(async move { me.apply_input(command, &target, limits, command_signal).await }))
                .await;
            match result {
                Ok(()) => follower.push(TerminalFrame::Ack {
                    sequence,
                    refusal: None,
                }),
                Err(TerminalFailure::Remote(RemoteFailure::ControlUnavailable(_, reason))) => {
                    follower.push(TerminalFrame::Ack {
                        sequence,
                        refusal: Some(reason),
                    })
                }
                Err(error) => {
                    if self.state.lock().unwrap().exited {
                        follower.push(TerminalFrame::Ack {
                            sequence,
                            refusal: Some(Refusal::NotRunning),
                        });
                    } else {
                        return Err(error);
                    }
                }
            }
        }
    }

    async fn apply_input(
        &self,
        command: TerminalInput,
        follower: &Arc<TerminalFollower>,
        limits: InputLimits,
        signal: Signal,
    ) -> Result<(), TerminalFailure> {
        if *signal.borrow() {
            return Err(TerminalFailure::Error(ABORTED.into()));
        }
        self.require_controller(follower)?;
        match command {
            TerminalInput::Write { data, typed, .. } => {
                if data.len() as f64 > limits.max_input_bytes {
                    return Err(TerminalFailure::Error(
                        "Terminal input exceeds the configured limit".into(),
                    ));
                }
                // Control passes before the write so queued agent input cannot follow the person's keystrokes.
                let take_over = {
                    let mut state = self.state.lock().unwrap();
                    let take = typed == Some(true) && state.info.control == TerminalParty::Agent;
                    if take {
                        state.info.control = TerminalParty::User;
                    }
                    take
                };
                if take_over {
                    self.broadcast_state();
                }
                self.invalidate_retention();
                self.handle.write(data).await?;
            }
            TerminalInput::Resize { cols, rows, .. } => {
                if !safe_integer(cols)
                    || cols < 2.0
                    || cols > limits.max_cols
                    || !safe_integer(rows)
                    || rows < 1.0
                    || rows > limits.max_rows
                {
                    return Err(TerminalFailure::Error(
                        "Terminal dimensions exceed the configured limits".into(),
                    ));
                }
                self.handle
                    .resize(cols.min(u16::MAX as f64) as u16, rows.min(u16::MAX as f64) as u16)
                    .await?;
                {
                    let mut state = self.state.lock().unwrap();
                    state.screen.resize(cols as i64, rows as i64);
                    state.info.cols = cols as u64;
                    state.info.rows = rows as u64;
                }
                self.broadcast_state();
            }
        }
        Ok(())
    }

    fn invalidate_retention(&self) {
        if let Some(retention) = &self.state.lock().unwrap().retention {
            retention.invalidate();
        }
    }

    fn require_controller(&self, follower: &Arc<TerminalFollower>) -> Result<(), TerminalFailure> {
        let state = self.state.lock().unwrap();
        if state.exited || state.closing.is_some() || state.info.state != TerminalState::Running {
            return Err(TerminalFailure::Remote(RemoteFailure::ControlUnavailable(
                "Terminal is not running".into(),
                Refusal::NotRunning,
            )));
        }
        let controls = state
            .controller
            .as_ref()
            .is_some_and(|controller| Arc::ptr_eq(controller, follower));
        if !controls || !follower.active() {
            return Err(TerminalFailure::Remote(RemoteFailure::ControlUnavailable(
                "Terminal input is controlled by another attachment".into(),
                Refusal::ReadOnly,
            )));
        }
        Ok(())
    }

    fn require_agent_control(&self) -> Result<(), AgentTerminalError> {
        let state = self.state.lock().unwrap();
        if state.exited || state.closing.is_some() || state.info.state != TerminalState::Running {
            return Err(AgentTerminalError::not_running());
        }
        if state.info.control != TerminalParty::Agent {
            return Err(AgentTerminalError::user_control());
        }
        Ok(())
    }

    /// Write agent input in order with browser input and output.
    pub fn agent_write(&self, data: String) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        self.enqueue(move |me| {
            Box::pin(async move {
                me.require_agent_control().map_err(TerminalFailure::Agent)?;
                me.invalidate_retention();
                me.handle.write(data).await?;
                Ok(())
            })
        })
    }

    /// Deliver a signal to the foreground process group on the agent's behalf.
    pub fn agent_signal(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, TerminalFailure>> {
        self.enqueue(move |me| {
            Box::pin(async move {
                me.require_agent_control().map_err(TerminalFailure::Agent)?;
                me.invalidate_retention();
                Ok(me.handle.signal_foreground(signal).await?)
            })
        })
    }

    /// Inspect the foreground process group without changing input control.
    pub fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        self.handle.inspect_foreground()
    }

    /// Wait until output received before the call, and input queued before it, are applied.
    pub fn drain(&self) -> BoxFuture<'static, ()> {
        self.enqueue(|_| Box::pin(async {}))
    }

    /// Render a newest-relative page of the screen as applied so far.
    pub fn read_screen(&self, request: TerminalScreenRequest) -> Result<TerminalScreenPage, AgentTerminalError> {
        let state = self.state.lock().unwrap();
        if state.screen_disposed {
            return Err(AgentTerminalError::unavailable());
        }
        let buffer = state.screen.active();
        Ok(page_lines(
            &render_lines(&buffer, 0, last_content_row(&buffer) + 1),
            request,
        ))
    }

    /// Mark the start of the cursor's logical line on the screen as applied so far.
    pub fn mark_screen(&self) -> Result<ScreenMark, AgentTerminalError> {
        let mut state = self.state.lock().unwrap();
        if state.screen_disposed {
            return Err(AgentTerminalError::unavailable());
        }
        let buffer = state.screen.active();
        let alternate = buffer.is_alternate();
        let offset = cursor_line_start(&buffer) - buffer.base_y() - buffer.cursor_y();
        let marker = state.screen.register_marker(offset);
        Ok(ScreenMark {
            terminal: self.arc(),
            alternate,
            marker,
        })
    }

    /// Publish a display name to every attached view.
    pub fn rename(&self, title: String) {
        self.state.lock().unwrap().info.title = title;
        self.broadcast_state();
    }

    /// Terminate the complete provider-owned process range before releasing its screen.
    pub fn close(&self) -> BoxFuture<'static, Result<(), String>> {
        let retention = self.state.lock().unwrap().retention.as_ref().map(TerminalRetention::close);
        match retention {
            Some(close) => close,
            None => self.close_process(),
        }
    }

    /// Stop unattended cleanup scheduling and await final process cleanup.
    pub fn dispose(&self) -> BoxFuture<'static, Result<(), String>> {
        let me = self.arc();
        Box::pin(async move {
            let retention = me.state.lock().unwrap().retention.clone();
            match retention {
                Some(retention) => retention.dispose().await,
                None => me.close_process().await,
            }
        })
    }

    fn close_process(&self) -> BoxFuture<'static, Result<(), String>> {
        let mut state = self.state.lock().unwrap();
        if let Some(closing) = state.closing.clone() {
            return Box::pin(settled(closing));
        }
        let (tx, rx) = watch::channel(None);
        state.closing = Some(rx.clone());
        drop(state);
        let me = self.arc();
        tokio::spawn(async move {
            let result = me.close_steps().await;
            if result.is_err() {
                me.state.lock().unwrap().closing = None;
            }
            tx.send_replace(Some(result));
        });
        Box::pin(settled(rx))
    }

    async fn close_steps(&self) -> Result<(), String> {
        self.handle.terminate().await?;
        let mut drained = self.drained.subscribe();
        let _ = drained.wait_for(|done| *done).await;
        if let Some(release) = &self.release {
            release().await;
        }
        let mut state = self.state.lock().unwrap();
        for follower in state.followers.drain(..) {
            follower.finish();
        }
        state.screen_disposed = true;
        // `screen.dispose()`: the emulator's memory goes with the terminal; reads are refused from here on.
        state.screen = Terminal::new(2, 1, 0);
        Ok(())
    }

    fn broadcast(&self, frame: TerminalFrame) {
        for follower in &self.state.lock().unwrap().followers {
            follower.push(frame.clone());
        }
    }

    async fn consume(self: Arc<Self>) {
        let mut decoder = Utf8Stream::default();
        let exited = self.clone();
        let done = self.handle.done();
        let outcome = tokio::spawn(async move {
            let result = done.await;
            if result.is_ok() {
                exited.state.lock().unwrap().exited = true;
            }
            result
        });
        if let Some(mut output) = self.handle.take_output() {
            while let Some(chunk) = output.recv().await {
                let data = decoder.decode(&chunk);
                self.output(data).await;
            }
        }
        let tail = decoder.finish();
        self.output(tail).await;
        let result = match outcome.await {
            Ok(result) => result,
            Err(error) => Err(error.to_string()),
        };
        {
            let mut state = self.state.lock().unwrap();
            match result {
                Ok(outcome) => {
                    state.info.state = TerminalState::Exited;
                    state.info.exit_code = outcome.exit_code;
                }
                Err(error) => {
                    state.info.state = TerminalState::Failed;
                    state.info.error = Some(error);
                }
            }
        }
        self.broadcast_state();
        self.drained.send_replace(true);
    }

    async fn output(&self, data: String) {
        if data.is_empty() {
            return;
        }
        self.enqueue(move |me| {
            Box::pin(async move {
                let frame = {
                    let mut state = me.state.lock().unwrap();
                    state.screen.write(&data);
                    state.sequence += 1;
                    TerminalFrame::Output {
                        sequence: state.sequence,
                        data,
                    }
                };
                me.broadcast(frame);
                me.advance();
            })
        })
        .await
    }
}

fn retention_activity(activity: crate::plugins::subprocess_terminal::TerminalActivity) -> Activity {
    Activity {
        state: match activity.state {
            ActivityState::Idle => RetentionState::Idle,
            ActivityState::Busy => RetentionState::Busy,
            ActivityState::Unknown => RetentionState::Unknown,
        },
        revision: activity.revision,
    }
}

/// One attachment (`attach`'s stream): the snapshot, then output, state and acknowledgements.
pub struct Attachment {
    terminal: Arc<BrowserTerminal>,
    follower: Arc<TerminalFollower>,
    reader: FollowerReader,
    baseline: Option<TerminalFrame>,
    detached: watch::Sender<bool>,
}

impl Attachment {
    /// The next frame; `Some(Err)` fails the stream (overflow or an input failure); `None` ends it.
    pub async fn next(&mut self) -> Option<Result<TerminalFrame, String>> {
        if let Some(baseline) = self.baseline.take() {
            return Some(Ok(baseline));
        }
        self.reader.next().await
    }

    /// Whether this attachment holds input control.
    pub fn writable(&self) -> bool {
        let state = self.terminal.state.lock().unwrap();
        BrowserTerminal::writable(&state, &self.follower)
    }
}

impl Drop for Attachment {
    fn drop(&mut self) {
        let was_controller = {
            let mut state = self.terminal.state.lock().unwrap();
            state.followers.retain(|follower| !Arc::ptr_eq(follower, &self.follower));
            let controls = state
                .controller
                .as_ref()
                .is_some_and(|controller| Arc::ptr_eq(controller, &self.follower));
            if controls {
                state.controller = None;
            }
            controls
        };
        self.follower.close();
        if was_controller {
            self.terminal.broadcast_state();
        }
        // The uplink's return wakes a pending read; a command being applied still completes.
        self.detached.send_replace(true);
    }
}
