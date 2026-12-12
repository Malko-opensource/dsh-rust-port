//! The daemon side of a run (`serveConnection`'s `execute`, daemon.ts:142-205) and the host side's daemon process
//! (`environment-local`/`environment-ssh` `transport.open`: `ctx.subprocess.spawn` with piped stdin and stdout, a
//! bounded stderr tail and a termination grace).
//!
//! A run gets a [`RunScope`]: its worker's `exec` requests run under the connection's limits (`maxBytes` is the
//! session's `maxMessageBytes`, the kill grace its `killGraceMs`) and its `call` requests go to the host through an
//! [`OriginCaller`], both under the run's signal, which the caller's cancellation aborts with the caller's reason and
//! the run's end aborts with "Execution environment run finished", so nothing the run started outlives it.

use super::js_value::JsGraph;
use super::{exec, ExecCancel, ExecOptions, ExecResult, Session};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// What a `run` request names by hash: a function source and its origin method names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunDefinition {
    pub source: String,
    pub methods: Vec<String>,
}

/// The error fields a worker and the daemon exchange (`WorkerError`, `describeError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerFailure {
    pub name: String,
    pub message: String,
    pub code: Option<String>,
}

impl WorkerFailure {
    /// `new Error(message)`.
    pub fn error(message: impl Into<String>) -> Self {
        WorkerFailure {
            name: "Error".into(),
            message: message.into(),
            code: None,
        }
    }
}

/// A bare reason is an `Error` with that message.
impl From<&str> for WorkerFailure {
    fn from(message: &str) -> Self {
        WorkerFailure::error(message)
    }
}

impl From<String> for WorkerFailure {
    fn from(message: String) -> Self {
        WorkerFailure::error(message)
    }
}

/// The limits the host set with `auth` that a run applies (daemon.ts `Session`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunLimits {
    pub max_message_bytes: u64,
    pub kill_grace_ms: u64,
    pub cancel_grace_ms: u64,
}

impl From<&Session> for RunLimits {
    fn from(session: &Session) -> Self {
        RunLimits {
            max_message_bytes: session.limits.max_message_bytes,
            kill_grace_ms: session.kill_grace_ms,
            cancel_grace_ms: session.limits.cancel_grace_ms,
        }
    }
}

/// The `exec` processes of a connection still running (`processes`): shutdown waits until it is empty.
#[derive(Clone, Default)]
pub struct ProcessSet(Arc<(Mutex<usize>, Condvar)>);

/// One tracked process; dropping it removes it from its set.
pub struct ProcessEntry(ProcessSet);

impl Drop for ProcessEntry {
    fn drop(&mut self) {
        let (count, idle) = &*(self.0).0;
        let mut count = count.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        idle.notify_all();
    }
}

impl ProcessSet {
    pub fn enter(&self) -> ProcessEntry {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        ProcessEntry(self.clone())
    }

    pub fn active(&self) -> usize {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `await Promise.all(processes)`.
    pub fn wait_idle(&self) {
        let (count, idle) = &*self.0;
        let mut count = count.lock().unwrap_or_else(|e| e.into_inner());
        while *count > 0 {
            count = idle.wait(count).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// The host's side of a worker's `call` (`peer.request('call', { run, method, params }, runSignal)`): blocks until
/// the host answers or `signal` aborts.
pub trait OriginCaller: Send + Sync {
    fn call(
        &self,
        run: u64,
        method: &str,
        params: &JsGraph,
        signal: &ExecCancel,
    ) -> Result<JsGraph, WorkerFailure>;
}

/// What a running definition may ask of the daemon. Cloning it keeps the same run: a clone used after the run ended
/// is refused with the run's end.
#[derive(Clone)]
pub struct RunScope {
    run: u64,
    limits: RunLimits,
    signal: ExecCancel,
    origin: Arc<dyn OriginCaller>,
    processes: ProcessSet,
}

impl RunScope {
    pub fn run(&self) -> u64 {
        self.run
    }

    /// The limits functions read as `env.limits` (`maxMessageBytes`), and the run's grace periods.
    pub fn limits(&self) -> RunLimits {
        self.limits
    }

    /// The run's signal: the worker's `cancel` (with the caller's reason), and the run's end.
    pub fn signal(&self) -> &ExecCancel {
        &self.signal
    }

    /// A worker's `exec` message.
    pub fn exec(
        &self,
        argv: &[&str],
        cwd: Option<&str>,
        input: Option<&str>,
    ) -> Result<ExecResult, WorkerFailure> {
        let _tracked = self.processes.enter();
        exec(
            argv,
            &ExecOptions {
                cwd: cwd.map(str::to_string),
                input: input.map(str::to_string),
                max_bytes: self.limits.max_message_bytes,
                kill_grace_ms: self.limits.kill_grace_ms,
                cancel: Some(self.signal.clone()),
            },
        )
    }

    /// A worker's `call` message: an origin method of the host, under the run's signal.
    pub fn call(&self, method: &str, params: &JsGraph) -> Result<JsGraph, WorkerFailure> {
        if let Some(reason) = self.signal.reason() {
            return Err(reason);
        }
        self.origin.call(self.run, method, params, &self.signal)
    }
}

/// Evaluates a definition's function in a worker (`runWorker`: a fresh `node:vm` context per run). `run` returns the
/// settled outcome; it must answer `scope.signal()` by settling.
pub trait DefinitionRunner: Send + Sync {
    fn run(
        &self,
        hash: &str,
        definition: &RunDefinition,
        args: &JsGraph,
        scope: &RunScope,
    ) -> Result<JsGraph, WorkerFailure>;

    /// `terminate(worker)`: the run did not settle within its stop time after cancellation; the worker running it
    /// must end and take no further run.
    fn terminate(&self, run: u64);
}

enum Event {
    Settled(Result<JsGraph, WorkerFailure>),
    Cancelled,
}

/// `execute(session, run, request, signal)`: run a definition with its scope. A cancellation by the caller
/// (`signal`) reaches the worker as the run's signal with the caller's reason; a run that has not settled
/// `floor(cancelGraceMs / 2)` ms later fails, and its worker is terminated. When the run ends, its signal aborts with
/// "Execution environment run finished", ending the processes and calls it left running.
#[allow(clippy::too_many_arguments)]
pub fn execute(
    runner: &Arc<dyn DefinitionRunner>,
    origin: &Arc<dyn OriginCaller>,
    processes: &ProcessSet,
    limits: RunLimits,
    run: u64,
    hash: &str,
    definition: &RunDefinition,
    args: &JsGraph,
    signal: &ExecCancel,
) -> Result<JsGraph, WorkerFailure> {
    let run_signal = ExecCancel::new();
    let (sender, events) = mpsc::channel();
    // `AbortSignal.any([signal, finished.signal])`, and the `abort` listener that posts `cancel` to the worker. The
    // check and the subscription are one step, so a cancellation between them is not lost.
    // Either way the cancellation arms the half-grace stop: a reason found at subscription is a cancellation that
    // raced the setup, which the original's listener would have heard.
    let (forward, cancelled) = (run_signal.clone(), sender.clone());
    let (listener, cancelled_at_start) = match signal.on_cancel(move |reason| {
        forward.cancel_with(reason.clone());
        let _ = cancelled.send(Event::Cancelled);
    }) {
        Ok(id) => (Some(id), false),
        Err(reason) => {
            run_signal.cancel_with(reason);
            (None, true)
        }
    };
    let scope = RunScope {
        run,
        limits,
        signal: run_signal.clone(),
        origin: Arc::clone(origin),
        processes: processes.clone(),
    };
    let worker = Arc::clone(runner);
    let (hash_owned, definition, args) = (hash.to_string(), definition.clone(), args.clone());
    std::thread::spawn(move || {
        let settled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            worker.run(&hash_owned, &definition, &args, &scope)
        }))
        .unwrap_or_else(|panic| {
            let message = panic
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "Execution environment worker failed".into());
            Err(WorkerFailure::error(message))
        });
        let _ = sender.send(Event::Settled(settled));
    });
    let stop_ms = limits.cancel_grace_ms / 2;
    let mut stopping: Option<Instant> =
        cancelled_at_start.then(|| Instant::now() + Duration::from_millis(stop_ms));
    let outcome = loop {
        let event = match stopping {
            None => events.recv().ok(),
            Some(deadline) => {
                match events.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Ok(event) => Some(event),
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        runner.terminate(run);
                        break Err(WorkerFailure::error(format!("Execution environment run did not stop within {stop_ms} ms of its cancellation; its worker was terminated")));
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => None,
                }
            }
        };
        match event {
            Some(Event::Settled(settled)) => break settled,
            Some(Event::Cancelled) => {
                stopping.get_or_insert_with(|| Instant::now() + Duration::from_millis(stop_ms));
            }
            None => {
                break Err(WorkerFailure::error(
                    "Execution environment worker exited during the run",
                ))
            }
        }
    };
    if let Some(id) = listener {
        signal.remove_listener(id);
    }
    run_signal.cancel_with("Execution environment run finished");
    outcome
}

// ---- The daemon process (host side) ----

/// The byte stream from the daemon (its stdout). Blocks without holding anything the writer or control need.
pub trait DaemonReader: Send {
    /// Read some bytes; `Ok(0)` is the end of the stream.
    fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, String>;
}

/// The byte stream to the daemon (its stdin).
pub trait DaemonWriter: Send {
    fn send(&mut self, frame: &[u8]) -> Result<(), String>;
}

/// The daemon process: termination, its end, and its stderr tail; usable from any thread.
pub trait DaemonControl: Send + Sync {
    /// `terminate()`: the termination procedure (SIGTERM to the process group, SIGKILL once the grace has passed).
    /// Idempotent, and a no-op once the process ended.
    fn terminate(&self);
    /// `done`: block until the process ended; `(exit code, signal name)`, or the provider's failure.
    fn wait(&self) -> Result<(Option<i32>, Option<String>), String>;
    /// The retained stderr (`collected.stderr.readFrom(0).text`): at most the configured bytes, the tail kept.
    fn stderr(&self) -> String;
}

/// A started daemon, split so one thread can block in [`DaemonReader::receive`] while others send, terminate or wait.
pub struct DaemonConnection {
    pub reader: Box<dyn DaemonReader>,
    pub writer: Box<dyn DaemonWriter>,
    pub control: Arc<dyn DaemonControl>,
}

/// `ctx.subprocess.spawn({ argv, cwd, graceMs, env, stdio: { stdin: 'pipe', stdout: 'pipe', stderr: { maxBytes } } })`.
#[derive(Clone, Copy, Debug)]
pub struct DaemonSpawn<'a> {
    pub argv: &'a [String],
    pub cwd: Option<&'a str>,
    /// Entries set on top of the inherited environment.
    pub env: &'a [(String, String)],
    pub grace_ms: u64,
    pub max_stderr_bytes: usize,
}

/// Starts daemon processes.
pub trait DaemonSpawner: Send + Sync {
    fn spawn(&self, spec: &DaemonSpawn) -> Result<DaemonConnection, String>;
}

/// The local subprocess provider's daemon: its own process group on POSIX, staged termination with the grace, and
/// stderr retained up to its cap (the tail) and drained for at most the grace after the process exits.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalDaemonSpawner;

struct PipeReader(std::process::ChildStdout);

impl DaemonReader for PipeReader {
    fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        loop {
            match self.0.read(buffer) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                other => return other.map_err(|e| e.to_string()),
            }
        }
    }
}

struct PipeWriter(std::process::ChildStdin);

impl DaemonWriter for PipeWriter {
    fn send(&mut self, frame: &[u8]) -> Result<(), String> {
        self.0
            .write_all(frame)
            .and_then(|()| self.0.flush())
            .map_err(|e| e.to_string())
    }
}

type Outcome = Result<(Option<i32>, Option<String>), String>;

#[derive(Default)]
struct ProcessState {
    outcome: Option<Outcome>,
    /// `terminationStarted`.
    terminating: bool,
    stderr: Vec<u8>,
    stderr_closed: bool,
    /// The outcome was published: the collector stops and drops the pipe, whoever still holds its other end.
    stderr_stopped: bool,
}

struct LocalControl {
    owner: Arc<TreeOwner>,
    grace: Duration,
    state: Arc<(Mutex<ProcessState>, Condvar)>,
}

impl LocalControl {
    fn lock(&self) -> std::sync::MutexGuard<'_, ProcessState> {
        self.state.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl DaemonControl for LocalControl {
    /// `terminateWithReason`: gated on the tree's observed exit, not on the direct child's outcome, so descendants
    /// left after the daemon exited are still ended. SIGTERM now, one SIGKILL after the grace unless the tree's
    /// exit was observed first; a watcher observes it (`observeRangeExit`) and latches it.
    fn terminate(&self) {
        let mut state = self.lock();
        if state.terminating || !self.owner.alive() {
            return;
        }
        state.terminating = true;
        drop(state);
        self.owner.signal(false);
        let (owner, shared, grace) = (Arc::clone(&self.owner), Arc::clone(&self.state), self.grace);
        std::thread::spawn(move || {
            let mut pause = Duration::from_millis(10);
            while owner.alive() {
                std::thread::sleep(pause);
                pause = (pause * 2).min(Duration::from_millis(200));
            }
            let (lock, changed) = &*shared;
            let _state = lock.lock().unwrap_or_else(|e| e.into_inner());
            changed.notify_all();
        });
        let (owner, shared) = (Arc::clone(&self.owner), Arc::clone(&self.state));
        std::thread::spawn(move || {
            let (lock, changed) = &*shared;
            let deadline = Instant::now() + grace;
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            while !owner.gone() {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    drop(state);
                    owner.signal(true);
                    return;
                }
                state = changed
                    .wait_timeout(state, left)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
        });
    }

    fn wait(&self) -> Outcome {
        let mut state = self.lock();
        loop {
            if let Some(outcome) = &state.outcome {
                return outcome.clone();
            }
            state = self.state.1.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }

    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.lock().stderr).into_owned()
    }
}

/// The daemon's process tree as subprocess-local's `fallbackOwner` owns it: its process group on POSIX, the tree
/// under its direct child on Windows. Every probe, every signal and the latching of absence happen under one lock,
/// as the original's check and synchronous signal share one event-loop turn: once any thread observed the tree
/// gone, no thread signals its id again (a reused group id included).
struct TreeOwner {
    pid: u32,
    /// The direct child's outcome is known.
    direct_settled: AtomicBool,
    probe: Mutex<Probe>,
}

#[derive(Default)]
struct Probe {
    /// The tree's exit was observed (`stopped`).
    gone: bool,
    /// A member found executing by an earlier `/proc` scan (`liveMember`).
    #[cfg(target_os = "linux")]
    live_member: Option<u32>,
}

impl TreeOwner {
    fn new(pid: u32) -> Self {
        Self {
            pid,
            direct_settled: AtomicBool::new(false),
            probe: Mutex::default(),
        }
    }

    fn probe(&self) -> std::sync::MutexGuard<'_, Probe> {
        self.probe.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn gone(&self) -> bool {
        self.probe().gone
    }

    /// `alive()`, latching absence.
    fn alive(&self) -> bool {
        let mut probe = self.probe();
        self.alive_locked(&mut probe)
    }

    fn alive_locked(&self, probe: &mut Probe) -> bool {
        if probe.gone {
            return false;
        }
        let alive = self.probe_tree(probe);
        if !alive {
            probe.gone = true;
        }
        alive
    }

    /// The group answers signal 0 (EPERM counts as alive, ESRCH as gone). On Linux, once the direct child
    /// settled, a scan proving only zombie or dead members left counts as gone; a scan proving nothing keeps the
    /// probe's answer (`linuxProcessGroupLiveMember`).
    #[cfg(unix)]
    #[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
    fn probe_tree(&self, probe: &mut Probe) -> bool {
        if unsafe { libc::kill(-(self.pid as i32), 0) } != 0 {
            return match std::io::Error::last_os_error().raw_os_error() {
                Some(libc::ESRCH) => false,
                Some(libc::EPERM) => true,
                // Not a POSIX group failure the original expects: the direct child decides.
                _ => !self.direct_settled.load(Ordering::SeqCst),
            };
        }
        #[cfg(target_os = "linux")]
        if self.direct_settled.load(Ordering::SeqCst) {
            match linux_group_live_member(self.pid, probe.live_member) {
                GroupMember::OnlyDead => return false,
                GroupMember::Live(member) => probe.live_member = Some(member),
                GroupMember::Unknown => {}
            }
        }
        true
    }

    /// Windows: alive while the direct child has not exited.
    #[cfg(not(unix))]
    fn probe_tree(&self, _probe: &mut Probe) -> bool {
        !self.direct_settled.load(Ordering::SeqCst)
    }

    /// `owner.signal(sig)`: nothing once the tree is gone; the check and the signal under the same lock.
    fn signal(&self, kill: bool) {
        let mut probe = self.probe();
        if !self.alive_locked(&mut probe) {
            return;
        }
        #[cfg(unix)]
        unsafe {
            let signal = if kill { libc::SIGKILL } else { libc::SIGTERM };
            // `signalTree`: a failed group signal falls back to the direct child while it is there
            // (`child.kill`), whose own failure is swallowed.
            if libc::kill(-(self.pid as i32), signal) != 0
                && !self.direct_settled.load(Ordering::SeqCst)
            {
                libc::kill(self.pid as i32, signal);
            }
        }
        // `taskkillProcessTree`: any signal force-terminates the tree.
        #[cfg(not(unix))]
        {
            let _ = kill;
            let _ = std::process::Command::new("taskkill")
                .args(["/PID", &self.pid.to_string(), "/T", "/F"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
        drop(probe);
    }
}

#[cfg(any(target_os = "linux", test))]
#[derive(Debug, PartialEq)]
pub(super) enum GroupMember {
    Live(u32),
    /// Every entry of the group is a zombie or dead.
    OnlyDead,
    /// `/proc` is unreadable or lists no entry of the group.
    Unknown,
}

/// `linuxProcessGroupLiveMember`: an executing member of the group, found first through the member an earlier
/// scan returned.
#[cfg(any(target_os = "linux", test))]
pub(super) fn linux_group_live_member(pgid: u32, known: Option<u32>) -> GroupMember {
    let quiescent = |state: &str| matches!(state, "Z" | "X" | "x");
    if let Some(member) = known {
        if let Some((pgrp, state)) = linux_stat(&member.to_string()) {
            if pgrp == i64::from(pgid) && !quiescent(state.as_str()) {
                return GroupMember::Live(member);
            }
        }
    }
    // The whole listing first (`readdirSync`): a listing that failed part way proves nothing, so a zombie seen
    // before the failure cannot stand for the group.
    let entries: Result<Vec<_>, _> = match std::fs::read_dir("/proc") {
        Ok(entries) => entries.collect(),
        Err(error) => Err(error),
    };
    let Ok(entries) = entries else {
        return GroupMember::Unknown;
    };
    let mut matched = false;
    for entry in entries {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Some((pgrp, state)) = linux_stat(&name) else {
            continue;
        };
        if pgrp != i64::from(pgid) {
            continue;
        }
        matched = true;
        if !quiescent(state.as_str()) {
            if let Ok(pid) = name.parse() {
                return GroupMember::Live(pid);
            }
        }
    }
    if matched {
        GroupMember::OnlyDead
    } else {
        GroupMember::Unknown
    }
}

/// `Number(text)` for a string: surrounding whitespace dropped, empty as 0, a signed decimal with fraction and
/// exponent, `Infinity`, or an unsigned `0x`/`0o`/`0b` integer; `None` for `NaN`.
#[cfg(any(target_os = "linux", test))]
pub(super) fn js_number(text: &str) -> Option<f64> {
    let text = text.trim_matches(js_space);
    if text.is_empty() {
        return Some(0.0);
    }
    let radix = match text.get(..2) {
        Some("0x" | "0X") => Some(16),
        Some("0o" | "0O") => Some(8),
        Some("0b" | "0B") => Some(2),
        _ => None,
    };
    if let Some(radix) = radix {
        let digits = &text[2..];
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return None;
        }
        return Some(digits.chars().fold(0.0, |n, c| {
            n * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
        }));
    }
    let (negative, body) = match text.as_bytes()[0] {
        b'-' => (true, &text[1..]),
        b'+' => (false, &text[1..]),
        _ => (false, text),
    };
    let value = if body == "Infinity" {
        f64::INFINITY
    } else {
        let bytes = body.as_bytes();
        let mut at = 0;
        let digits = |at: &mut usize| {
            let start = *at;
            while *at < bytes.len() && bytes[*at].is_ascii_digit() {
                *at += 1;
            }
            *at - start
        };
        let mut mantissa = digits(&mut at);
        if at < bytes.len() && bytes[at] == b'.' {
            at += 1;
            mantissa += digits(&mut at);
        }
        if mantissa == 0 {
            return None;
        }
        if at < bytes.len() && (bytes[at] == b'e' || bytes[at] == b'E') {
            at += 1;
            if at < bytes.len() && (bytes[at] == b'+' || bytes[at] == b'-') {
                at += 1;
            }
            if digits(&mut at) == 0 {
                return None;
            }
        }
        if at != bytes.len() {
            return None;
        }
        body.parse::<f64>().ok()?
    };
    Some(if negative { -value } else { value })
}

/// JavaScript's whitespace (`\s`, `trim`): Unicode `White_Space` without U+0085, plus U+FEFF.
#[cfg(any(target_os = "linux", test))]
fn js_space(c: char) -> bool {
    c == '\u{FEFF}' || (c.is_whitespace() && c != '\u{0085}')
}

/// `Number.isSafeInteger`, as the integer it is.
#[cfg(any(target_os = "linux", test))]
fn safe_integer(value: f64) -> Option<i64> {
    (value.is_finite() && value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0)
        .then_some(value as i64)
}

/// `readLinuxStat`: `/proc/<pid>/stat` read as UTF-8 with replacement, like `readFileSync(path, 'utf8')`;
/// `None` for an unreadable or malformed entry.
#[cfg(any(target_os = "linux", test))]
fn linux_stat(pid: &str) -> Option<(i64, String)> {
    let bytes = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    parse_proc_stat(&String::from_utf8_lossy(&bytes))
}

/// `parseProcStat`: the group and state, with the original's checks (a pid before `(`, the `)` after it, six
/// numeric fields, a one-unit state, a start time).
#[cfg(any(target_os = "linux", test))]
pub(super) fn parse_proc_stat(text: &str) -> Option<(i64, String)> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if open == 0 || close <= open {
        return None;
    }
    let number = |field: &str| js_number(field).and_then(safe_integer);
    number(&text[..open])?;
    // `text.slice(close + 2).trim().split(/\s+/)`: one UTF-16 unit skipped after `)`, then JavaScript's
    // whitespace. A supplementary character there leaves its low surrogate, which is no whitespace and counts as one
    // unit; U+FFFD stands in for it.
    let after = &text[close + 1..];
    let mut skipped = after.chars();
    let orphan = skipped.next().is_some_and(|c| c.len_utf16() == 2);
    let remainder = skipped.as_str();
    let joined;
    let remainder = if orphan {
        joined = format!("\u{FFFD}{remainder}");
        joined.as_str()
    } else {
        remainder
    };
    let rest: Vec<&str> = remainder
        .split(js_space)
        .filter(|field| !field.is_empty())
        .collect();
    let state = rest.first().copied().unwrap_or("");
    for index in 1..=5 {
        number(rest.get(index).copied().unwrap_or("x"))?;
    }
    if state.encode_utf16().count() != 1 || rest.get(19).is_none() {
        return None;
    }
    Some((number(rest[2])?, state.to_string()))
}

/// One step of the stderr collector: what the pipe holds, without blocking past a short wait, so the collector
/// sees its stop at settlement and drops the pipe (`stream.destroy()`) instead of blocking in a read a surviving
/// descendant can hold forever.
enum Pulled {
    Data(usize),
    Nothing,
    End,
}

/// POSIX: wait up to `wait_ms` for data or the end (`poll`), without holding the pipe's lock.
#[cfg(unix)]
fn ready(fd: std::os::fd::RawFd, wait_ms: i32) -> bool {
    let mut poll = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    // Only a positive count permits the read: -1 (a failed poll) must not lead into a read that can block.
    unsafe { libc::poll(&mut poll, 1, wait_ms) > 0 }
}

/// POSIX: a read only when `poll` says it will not block.
#[cfg(unix)]
fn pull(pipe: &mut std::process::ChildStderr, buffer: &mut [u8]) -> Pulled {
    use std::os::fd::AsRawFd;
    if !ready(pipe.as_raw_fd(), 0) {
        return Pulled::Nothing;
    }
    read_into(pipe, buffer)
}

/// Windows: `PeekNamedPipe` says what is waiting; only that much is read, so the read never blocks. A failed
/// peek (the write end closed and the pipe drained) lets the read report the end.
#[cfg(windows)]
fn pull(pipe: &mut std::process::ChildStderr, buffer: &mut [u8]) -> Pulled {
    use std::os::windows::io::AsRawHandle;
    let mut available: u32 = 0;
    let peeked = unsafe {
        windows_sys::Win32::System::Pipes::PeekNamedPipe(
            pipe.as_raw_handle() as _,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &mut available,
            std::ptr::null_mut(),
        )
    };
    if peeked != 0 && available == 0 {
        return Pulled::Nothing;
    }
    let take = if peeked == 0 {
        buffer.len()
    } else {
        buffer.len().min(available as usize)
    };
    read_into(pipe, &mut buffer[..take])
}

/// Bytes waiting in the pipe now (`FIONREAD`; `PeekNamedPipe` on Windows), which a read takes without blocking.
#[cfg(unix)]
fn available(pipe: &std::process::ChildStderr) -> usize {
    use std::os::fd::AsRawFd;
    let mut count: libc::c_int = 0;
    if unsafe { libc::ioctl(pipe.as_raw_fd(), libc::FIONREAD, &mut count) } != 0 {
        return 0;
    }
    usize::try_from(count).unwrap_or(0)
}

#[cfg(windows)]
fn available(pipe: &std::process::ChildStderr) -> usize {
    use std::os::windows::io::AsRawHandle;
    let mut count: u32 = 0;
    let peeked = unsafe {
        windows_sys::Win32::System::Pipes::PeekNamedPipe(
            pipe.as_raw_handle() as _,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &mut count,
            std::ptr::null_mut(),
        )
    };
    if peeked == 0 {
        0
    } else {
        count as usize
    }
}

/// Wait, without holding any lock, until the child has exited, leaving it unreaped (`waitid` with `WNOWAIT`;
/// on Windows the process handle stays open, so its pid stays reserved). `false` when the exit could not be
/// proven.
#[cfg(unix)]
fn exited_unreaped(child: &std::process::Child) -> bool {
    loop {
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let waited = unsafe {
            libc::waitid(
                libc::P_PID,
                child.id() as libc::id_t,
                &mut info,
                libc::WEXITED | libc::WNOWAIT,
            )
        };
        if waited == 0 {
            return true;
        }
        if std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            return false;
        }
    }
}

#[cfg(windows)]
fn exited_unreaped(child: &std::process::Child) -> bool {
    use std::os::windows::io::AsRawHandle;
    unsafe {
        windows_sys::Win32::System::Threading::WaitForSingleObject(
            child.as_raw_handle() as _,
            windows_sys::Win32::System::Threading::INFINITE,
        ) == windows_sys::Win32::Foundation::WAIT_OBJECT_0
    }
}

fn read_into(pipe: &mut std::process::ChildStderr, buffer: &mut [u8]) -> Pulled {
    match pipe.read(buffer) {
        Ok(0) => Pulled::End,
        Ok(n) => Pulled::Data(n),
        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => Pulled::Nothing,
        Err(_) => Pulled::End,
    }
}

/// Keep the newest `cap` bytes of stderr.
fn keep_tail(state: &mut ProcessState, chunk: &[u8], cap: usize) {
    state.stderr.extend_from_slice(chunk);
    let excess = state.stderr.len().saturating_sub(cap);
    state.stderr.drain(..excess);
}

impl DaemonSpawner for LocalDaemonSpawner {
    fn spawn(&self, spec: &DaemonSpawn) -> Result<DaemonConnection, String> {
        use std::process::{Command, Stdio};
        let Some((program, args)) = spec.argv.split_first() else {
            return Err("spawn requires a command".into());
        };
        let mut command = Command::new(program);
        command
            .args(args)
            .envs(spec.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = spec.cwd {
            command.current_dir(cwd);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut child = command
            .spawn()
            .map_err(|e| super::spawn_error(program, &e))?;
        let pid = child.id();
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        // The collector and the waiter's final drain share the pipe; whoever holds it also appends under the state
        // lock (pipe, then state), so a chunk read before the seal is never dropped after a later one was kept. The
        // collector waits for data without the pipe's lock, so the drain is never kept from it.
        let stderr = child.stderr.take().expect("piped stderr");
        #[cfg(unix)]
        let fd = std::os::fd::AsRawFd::as_raw_fd(&stderr);
        let stderr = Arc::new(Mutex::new(stderr));
        let state: Arc<(Mutex<ProcessState>, Condvar)> = Arc::default();
        let grace = Duration::from_millis(spec.grace_ms);
        let cap = spec.max_stderr_bytes;
        let (collected, pipe) = (Arc::clone(&state), Arc::clone(&stderr));
        std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            loop {
                // The descriptor stays open while this thread holds the pipe.
                #[cfg(unix)]
                ready(fd, 50);
                let mut held = pipe.lock().unwrap_or_else(|e| e.into_inner());
                if collected
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .stderr_stopped
                {
                    return;
                }
                match pull(&mut held, &mut buffer) {
                    Pulled::Data(n) => {
                        let mut state = collected.0.lock().unwrap_or_else(|e| e.into_inner());
                        if state.stderr_stopped {
                            return;
                        }
                        keep_tail(&mut state, &buffer[..n], cap);
                    }
                    Pulled::Nothing => {
                        drop(held);
                        // Windows peeks without waiting; the final drain at the seal takes what came meanwhile.
                        #[cfg(windows)]
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Pulled::End => break,
                }
            }
            let mut state = collected.0.lock().unwrap_or_else(|e| e.into_inner());
            state.stderr_closed = true;
            collected.1.notify_all();
        });
        let owner = Arc::new(TreeOwner::new(pid));
        let (waited, settled) = (Arc::clone(&state), Arc::clone(&owner));
        std::thread::spawn(move || {
            // The child is reaped, and the settled flag set, under the owner's lock that every signal holds: a
            // signal sent with the flag clear reaches the child itself (exited at most, never reaped, so its pid
            // cannot be recycled), as the original's `child.kill` reaches its own `ChildProcess`.
            // The exit is awaited outside the lock (a signal must get through meanwhile); only a proven exit
            // lets the reap run under it. Without that proof the reap is polled, never blocking under the lock.
            // The child, and on Windows its handle holding the pid, lives until the outcome is published.
            let status = if exited_unreaped(&child) {
                let _probe = settled.probe();
                settled.direct_settled.store(true, Ordering::SeqCst);
                child.wait()
            } else {
                loop {
                    let probe = settled.probe();
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            settled.direct_settled.store(true, Ordering::SeqCst);
                            break Ok(status);
                        }
                        Ok(None) => {
                            drop(probe);
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(error) => {
                            settled.direct_settled.store(true, Ordering::SeqCst);
                            break Err(error);
                        }
                    }
                }
            };
            let (lock, changed) = &*waited;
            let deadline = Instant::now() + grace;
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            // An inherited descriptor held by a survivor cannot hold the outcome open past the grace.
            while !state.stderr_closed {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                state = changed
                    .wait_timeout(state, left)
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            drop(state);
            // What reached the pipe by the boundary is collected: the count waiting there now, read whole (so the
            // tail is kept) and nothing written after it, so a survivor writing on cannot hold the seal.
            let mut held = stderr.lock().unwrap_or_else(|e| e.into_inner());
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            if !state.stderr_closed {
                let mut left = available(&held);
                let mut buffer = [0u8; 8192];
                while left > 0 {
                    let take = left.min(buffer.len());
                    match held.read(&mut buffer[..take]) {
                        Ok(0) => break,
                        Ok(n) => {
                            keep_tail(&mut state, &buffer[..n], cap);
                            left -= n;
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(_) => break,
                    }
                }
            }
            state.outcome = Some(
                status
                    .map(|s| (s.code(), super::exit_signal(&s)))
                    .map_err(|e| e.to_string()),
            );
            // The wait boundary: the tail is final from here on.
            state.stderr_stopped = true;
            changed.notify_all();
        });
        Ok(DaemonConnection {
            reader: Box::new(PipeReader(stdout)),
            writer: Box::new(PipeWriter(stdin)),
            control: Arc::new(LocalControl {
                owner,
                grace,
                state,
            }),
        })
    }
}
