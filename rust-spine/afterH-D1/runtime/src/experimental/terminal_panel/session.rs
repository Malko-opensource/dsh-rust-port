//! `session.ts`: a persistent terminal backed by a visible Agent terminal of the terminal controller. Sends wait for
//! output silence, a foreground stdin wait, a timeout or the shell's exit; the user's first typed input takes the
//! terminal over.
use crate::leaf_modules::output_retention::{Chunk, TextRetainer, TextRetentionStrategy};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::{TerminalForeground, TerminalSignal};
use crate::plugins::terminal::{
    BackendSession, ReadRequest, ReadResult, SendOperation, SendRequest, SendResult, SessionStatus, TerminalError,
    WaitReason,
};
use crate::plugins::terminal_controller::agent::{AgentTerminalError, AgentTerminalErrorCode};
use crate::plugins::terminal_controller::controller::{AgentTerminal, SandboxPolicy};
use crate::plugins::terminal_controller::terminal::{abort_wait, MarkedLines, ScreenMark, TerminalFailure};
use crate::plugins::terminal_controller::types::{
    TerminalScreenPage, TerminalScreenRequest, TerminalState, WebTerminalInfo,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
use tokio::time::{sleep, Duration, Instant};

pub const TAKEN_OVER: &str =
    "The user has taken over this terminal; read it with terminal_read or open a new terminal.";
pub const POLICY_CHANGED: &str = "The session sandbox settings changed after this terminal opened, so it no longer accepts input; open a new terminal with terminal_open. You can still read, signal or close this one.";
const DEFAULT_READ_LINES: f64 = 500.0;

/// A screen mark (`TerminalScreenMark`).
pub trait PanelMark: Send + Sync {
    fn lines(&self) -> Result<MarkedLines, AgentTerminalError>;
    fn dispose(&self);
}

impl PanelMark for ScreenMark {
    fn lines(&self) -> Result<MarkedLines, AgentTerminalError> {
        ScreenMark::lines(self)
    }
    fn dispose(&self) {
        ScreenMark::dispose(self)
    }
}

/// `PanelTerminal`: the parts of `AgentTerminal` the panel uses.
pub trait PanelTerminal: Send + Sync {
    fn pid(&self) -> i64;
    fn info(&self) -> WebTerminalInfo;
    fn revision(&self) -> u64;
    fn changed(&self, after: u64, signal: Signal) -> BoxFuture<'static, Result<u64, String>>;
    fn drain(&self) -> BoxFuture<'static, ()>;
    fn write(&self, data: String) -> BoxFuture<'static, Result<(), TerminalFailure>>;
    fn read(&self, request: TerminalScreenRequest) -> Result<TerminalScreenPage, AgentTerminalError>;
    fn mark(&self) -> Result<Box<dyn PanelMark>, AgentTerminalError>;
    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>>;
    fn signal(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, TerminalFailure>>;
    fn close(&self) -> BoxFuture<'static, Result<(), TerminalFailure>>;
}

impl PanelTerminal for AgentTerminal {
    fn pid(&self) -> i64 {
        AgentTerminal::pid(self)
    }
    fn info(&self) -> WebTerminalInfo {
        AgentTerminal::info(self)
    }
    fn revision(&self) -> u64 {
        AgentTerminal::revision(self)
    }
    fn changed(&self, after: u64, signal: Signal) -> BoxFuture<'static, Result<u64, String>> {
        let me = self.clone();
        Box::pin(async move { AgentTerminal::changed(&me, after, signal).await })
    }
    fn drain(&self) -> BoxFuture<'static, ()> {
        AgentTerminal::drain(self)
    }
    fn write(&self, data: String) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        AgentTerminal::write(self, data)
    }
    fn read(&self, request: TerminalScreenRequest) -> Result<TerminalScreenPage, AgentTerminalError> {
        AgentTerminal::read(self, request)
    }
    fn mark(&self) -> Result<Box<dyn PanelMark>, AgentTerminalError> {
        AgentTerminal::mark(self).map(|mark| Box::new(mark) as Box<dyn PanelMark>)
    }
    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        AgentTerminal::inspect_foreground(self)
    }
    fn signal(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, TerminalFailure>> {
        AgentTerminal::signal(self, signal)
    }
    fn close(&self) -> BoxFuture<'static, Result<(), TerminalFailure>> {
        let me = self.clone();
        Box::pin(async move { AgentTerminal::close(&me).await })
    }
}

/// `PanelSendOptions`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelSendOptions {
    pub prompt_silence_ms: f64,
    pub probe_interval_ms: f64,
    pub idle_silence_ms: f64,
    pub timeout_ms: f64,
    pub max_read_bytes: f64,
}

/// `PanelTerminalPolicy`.
#[derive(Clone)]
pub struct PanelTerminalPolicy {
    pub launched: SandboxPolicy,
    pub current: Arc<dyn Fn() -> SandboxPolicy + Send + Sync>,
}

/// `samePolicy`: mode, workspace root and the sorted additional writable roots.
pub fn same_policy(left: &SandboxPolicy, right: &SandboxPolicy) -> bool {
    let roots = |policy: &SandboxPolicy| {
        let mut roots: Vec<String> = policy
            .value
            .get("additionalWritableRoots")
            .and_then(|value| value.as_array())
            .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        roots.sort();
        roots.join("\0")
    };
    left.mode == right.mode
        && left.value.get("workspaceRoot") == right.value.get("workspaceRoot")
        && roots(left) == roots(right)
}

/// `modelError`: the user's takeover reads as `TAKEN_OVER`.
pub fn model_error(error: TerminalFailure) -> TerminalError {
    match error {
        TerminalFailure::Agent(error) if error.code == AgentTerminalErrorCode::UserControl => {
            TerminalError::error(TAKEN_OVER)
        }
        TerminalFailure::Agent(error) => TerminalError::named_error(AgentTerminalError::NAME, error.message),
        other => TerminalError::error(other.message()),
    }
}

/// `statusOf(info)`.
pub fn status_of(info: &WebTerminalInfo) -> SessionStatus {
    if info.state == TerminalState::Running {
        SessionStatus::Running
    } else {
        SessionStatus::Exited {
            exit_code: info.exit_code,
            signal: None,
        }
    }
}

/// `inspect(terminal)`: the foreground, or none when inspection fails.
pub async fn inspect(terminal: &dyn PanelTerminal) -> Option<TerminalForeground> {
    terminal.inspect_foreground().await.ok().flatten()
}

/// `waitsForInput`: the shell itself is in the foreground, or the foreground group waits on stdin.
pub fn waits_for_input(terminal: &dyn PanelTerminal, foreground: Option<TerminalForeground>) -> bool {
    foreground.is_some_and(|f| f.process_group_id == terminal.pid() || f.input_waiting)
}

/// `changedWithin`: whether output or state changed after `revision` within `delay_ms` (false on stop).
pub async fn changed_within(terminal: &dyn PanelTerminal, revision: u64, delay_ms: f64, stop: &Signal) -> bool {
    if terminal.revision() > revision {
        return true;
    }
    let (_keep, wait) = watch::channel(false);
    let mut stop = stop.clone();
    tokio::select! {
        changed = terminal.changed(revision, wait) => changed.is_ok(),
        _ = sleep(Duration::from_millis(delay_ms.max(0.0) as u64)) => false,
        _ = abort_wait(&mut stop) => false,
    }
}

/// `newestBytes`: the newest whole text within `max_bytes` (a tail `TextRetainer`).
pub fn newest_bytes(text: &str, max_bytes: f64) -> (String, bool) {
    let mut retainer = TextRetainer::new(TextRetentionStrategy::Tail { max_bytes }).expect("a non-negative budget");
    retainer.push(Chunk::Bytes(text.as_bytes().to_vec())).expect("a byte chunk");
    let kept = retainer.finish().expect("byte chunks only");
    (String::from_utf16_lossy(&kept.text), kept.truncated)
}

fn no_lines() -> MarkedLines {
    MarkedLines {
        lines: Vec::new(),
        truncated: false,
    }
}

/// `OutputReader`: complete lines since the mark, consumed incrementally.
struct OutputReader {
    terminal: Arc<dyn PanelTerminal>,
    mark: Box<dyn PanelMark>,
    max_bytes: f64,
}

impl OutputReader {
    fn render(&self) -> Result<MarkedLines, TerminalError> {
        match self.mark.lines() {
            Ok(lines) => Ok(lines),
            Err(error) if error.code == AgentTerminalErrorCode::Unavailable => Ok(no_lines()),
            Err(error) => Err(TerminalError::named_error(AgentTerminalError::NAME, error.message)),
        }
    }

    fn consume(&mut self) -> Result<(String, bool), TerminalError> {
        let rendered = self.render()?;
        let complete = &rendered.lines[..rendered.lines.len().saturating_sub(1)];
        if complete.is_empty() && !rendered.truncated {
            return Ok((String::new(), false));
        }
        self.mark.dispose();
        self.mark = self
            .terminal
            .mark()
            .map_err(|error| TerminalError::named_error(AgentTerminalError::NAME, error.message))?;
        let joined: String = complete.iter().map(|line| format!("{line}\n")).collect();
        let (text, truncated) = newest_bytes(&joined, self.max_bytes);
        Ok((text, truncated || rendered.truncated))
    }

    fn remainder(&self) -> Result<(String, bool), TerminalError> {
        let rendered = self.render()?;
        let (text, truncated) = newest_bytes(&rendered.lines.join("\n"), self.max_bytes);
        Ok((text, truncated || rendered.truncated))
    }
}

type Done = watch::Sender<Option<Result<SendResult, TerminalError>>>;

/// `PanelSend`.
pub struct PanelSend {
    terminal: Arc<dyn PanelTerminal>,
    options: PanelSendOptions,
    reader: Mutex<Option<OutputReader>>,
    finished: AtomicBool,
    cancel_requested: AtomicBool,
    write_issued: AtomicBool,
    stop: watch::Sender<bool>,
    done: Done,
}

impl PanelSend {
    fn start(
        terminal: Arc<dyn PanelTerminal>,
        request: SendRequest,
        options: PanelSendOptions,
        settled: Box<dyn FnOnce() + Send>,
    ) -> Arc<Self> {
        let send = Arc::new(Self {
            terminal,
            options,
            reader: Mutex::new(None),
            finished: AtomicBool::new(false),
            cancel_requested: AtomicBool::new(false),
            write_issued: AtomicBool::new(false),
            stop: watch::channel(false).0,
            done: watch::channel(None).0,
        });
        let abort = request.signal.clone().map(|mut signal| {
            let target = send.clone();
            tokio::spawn(async move {
                abort_wait(&mut signal).await;
                target.cancel();
            })
        });
        let runner = send.clone();
        tokio::spawn(async move {
            let result = runner.run(request).await;
            runner.finished.store(true, Ordering::SeqCst);
            if let Some(reader) = runner.reader.lock().unwrap().as_ref() {
                reader.mark.dispose();
            }
            if let Some(abort) = abort {
                abort.abort();
            }
            settled();
            runner.done.send_replace(Some(result));
        });
        send
    }

    /// `release()`: end the readiness wait (the session is closing).
    pub fn release(&self) {
        self.stop.send_replace(true);
    }

    fn interrupt(&self) {
        let signalled = self.terminal.signal(TerminalSignal::Int);
        // A refused interrupt leaves the send to its own outcome.
        tokio::spawn(async move {
            let _ = signalled.await;
        });
    }

    async fn run(&self, request: SendRequest) -> Result<SendResult, TerminalError> {
        let terminal = self.terminal.clone();
        let options = self.options;
        terminal.drain().await;
        let mark = terminal
            .mark()
            .map_err(|error| model_error(TerminalFailure::Agent(error)))?;
        *self.reader.lock().unwrap() = Some(OutputReader {
            terminal: terminal.clone(),
            mark,
            max_bytes: options.max_read_bytes,
        });
        let input = format!("{}{}", request.text, if request.submit { "\r" } else { "" });
        if !input.is_empty() && !self.cancel_requested.load(Ordering::SeqCst) {
            self.write_issued.store(true, Ordering::SeqCst);
            terminal.write(input).await.map_err(model_error)?;
        }
        let ms = |duration: Duration| duration.as_secs_f64() * 1000.0;
        let started = Instant::now();
        let mut revision = terminal.revision();
        let mut last_change = started;
        let mut last_probe: Option<Instant> = None;
        let stop = self.stop.subscribe();
        loop {
            if *stop.borrow() || terminal.info().state != TerminalState::Running {
                return self.settle(WaitReason::SessionExit).await;
            }
            let time = Instant::now();
            if ms(time - started) >= options.timeout_ms {
                return self.settle(WaitReason::Timeout).await;
            }
            if ms(time - last_change) >= options.idle_silence_ms {
                return self.settle(WaitReason::InferredIdle).await;
            }
            let since_probe = last_probe.map_or(f64::INFINITY, |probe| ms(time - probe));
            if ms(time - last_change) >= options.prompt_silence_ms && since_probe >= options.probe_interval_ms {
                last_probe = Some(time);
                let foreground = inspect(terminal.as_ref()).await;
                if terminal.revision() != revision {
                    revision = terminal.revision();
                    last_change = Instant::now();
                } else if waits_for_input(terminal.as_ref(), foreground) {
                    return self.settle(WaitReason::StdinRead).await;
                }
                continue;
            }
            let offset = |base: Instant, delay: f64| base + Duration::from_secs_f64(delay.max(0.0) / 1000.0);
            let probe_at = match last_probe {
                Some(probe) => offset(last_change, options.prompt_silence_ms).max(offset(probe, options.probe_interval_ms)),
                None => offset(last_change, options.prompt_silence_ms),
            };
            let wake = offset(started, options.timeout_ms)
                .min(offset(last_change, options.idle_silence_ms))
                .min(probe_at);
            let delay = ms(wake.saturating_duration_since(Instant::now()));
            if changed_within(terminal.as_ref(), revision, delay, &stop).await {
                revision = terminal.revision();
                last_change = Instant::now();
            }
        }
    }

    async fn settle(&self, reason: WaitReason) -> Result<SendResult, TerminalError> {
        self.finished.store(true, Ordering::SeqCst);
        self.terminal.drain().await;
        let (viewport, truncated) = match self.reader.lock().unwrap().as_ref() {
            Some(reader) => reader.remainder()?,
            None => (String::new(), false),
        };
        Ok(SendResult {
            viewport,
            wait_reason: reason,
            session_status: status_of(&self.terminal.info()),
            truncated,
        })
    }
}

impl SendOperation for PanelSend {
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
        if self.finished.load(Ordering::SeqCst) {
            return (String::new(), false);
        }
        match self.reader.lock().unwrap().as_mut() {
            Some(reader) => reader.consume().unwrap_or_default(),
            None => (String::new(), false),
        }
    }

    fn cancel(&self) -> bool {
        if self.finished.load(Ordering::SeqCst) {
            return false;
        }
        if !self.cancel_requested.swap(true, Ordering::SeqCst) && self.write_issued.load(Ordering::SeqCst) {
            self.interrupt();
        }
        true
    }
}

/// `PanelTerminalSession`.
pub struct PanelTerminalSession {
    terminal: Arc<dyn PanelTerminal>,
    motd: String,
    options: PanelSendOptions,
    policy: PanelTerminalPolicy,
    active: Arc<Mutex<Option<Arc<PanelSend>>>>,
    closing: AtomicBool,
}

impl PanelTerminalSession {
    pub fn new(
        terminal: Arc<dyn PanelTerminal>,
        motd: String,
        options: PanelSendOptions,
        policy: PanelTerminalPolicy,
    ) -> Self {
        Self {
            terminal,
            motd,
            options,
            policy,
            active: Arc::default(),
            closing: AtomicBool::new(false),
        }
    }
}

impl BackendSession for PanelTerminalSession {
    fn motd(&self) -> String {
        self.motd.clone()
    }

    fn pid(&self) -> Option<i64> {
        Some(self.terminal.pid())
    }

    fn start_send(&self, request: SendRequest) -> Result<Arc<dyn SendOperation>, TerminalError> {
        if self.closing.load(Ordering::SeqCst) {
            return Err(TerminalError::error("PTY session is closing"));
        }
        if self.active.lock().unwrap().is_some() {
            return Err(TerminalError::coded("PTY session already has an active send", "SEND_ACTIVE"));
        }
        let info = self.terminal.info();
        if info.state != TerminalState::Running {
            return Err(TerminalError::error("PTY session has exited"));
        }
        if info.control != crate::plugins::terminal_controller::types::TerminalParty::Agent {
            return Err(TerminalError::error(TAKEN_OVER));
        }
        if !same_policy(&self.policy.launched, &(self.policy.current)()) {
            return Err(TerminalError::error(POLICY_CHANGED));
        }
        if request.signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(TerminalError::error("PTY send aborted before write"));
        }
        let active = self.active.clone();
        let send = PanelSend::start(
            self.terminal.clone(),
            request,
            self.options,
            Box::new(move || {
                active.lock().unwrap().take();
            }),
        );
        *self.active.lock().unwrap() = Some(send.clone());
        Ok(send)
    }

    fn read(&self, request: ReadRequest) -> Result<ReadResult, TerminalError> {
        let offset = request.offset.unwrap_or(0.0);
        let count = request.count.unwrap_or(DEFAULT_READ_LINES);
        let safe = |value: f64| value.is_finite() && value.trunc() == value && value.abs() <= 9_007_199_254_740_991.0;
        if !safe(offset) || offset < 0.0 {
            return Err(TerminalError::error("PTY read offset must be a non-negative safe integer"));
        }
        if !safe(count) || count <= 0.0 {
            return Err(TerminalError::error("PTY read count must be a positive safe integer"));
        }
        let page = self
            .terminal
            .read(TerminalScreenRequest {
                offset,
                count,
                max_bytes: self.options.max_read_bytes,
            })
            .map_err(|error| TerminalError::named_error(AgentTerminalError::NAME, error.message))?;
        Ok(ReadResult {
            text: page.text,
            total_lines: page.total_lines,
            line_begin: page.line_begin,
            line_end: page.line_end,
            truncated: page.truncated,
        })
    }

    fn signal(&self, signal: &str) -> BoxFuture<'static, Result<i64, TerminalError>> {
        if self.closing.load(Ordering::SeqCst) {
            return Box::pin(async { Err(TerminalError::error("PTY session is closing")) });
        }
        let Some(signal) = TerminalSignal::parse(signal) else {
            let message = format!("unsupported terminal signal {signal}");
            return Box::pin(async move { Err(TerminalError::error(message)) });
        };
        let signalled = self.terminal.signal(signal);
        Box::pin(async move { signalled.await.map_err(model_error) })
    }

    fn status(&self) -> SessionStatus {
        status_of(&self.terminal.info())
    }

    fn close(&self, _reason: &str) -> BoxFuture<'static, Result<(), TerminalError>> {
        self.closing.store(true, Ordering::SeqCst);
        let terminal = self.terminal.clone();
        let active = self.active.lock().unwrap().clone();
        Box::pin(async move {
            let result = if terminal.info().control == crate::plugins::terminal_controller::types::TerminalParty::Agent {
                match terminal.close().await {
                    Err(TerminalFailure::Agent(error)) if error.code == AgentTerminalErrorCode::UserControl => Ok(()),
                    Err(error) => Err(TerminalError::error(error.message())),
                    Ok(()) => Ok(()),
                }
            } else {
                Ok(())
            };
            if let Some(active) = active {
                active.release();
            }
            result
        })
    }
}
