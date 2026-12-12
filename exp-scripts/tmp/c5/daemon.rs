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

    /// The failure of the daemon's `exec` as `describeError` reports its rejection.
    fn of_exec(message: String) -> Self {
        let name = if message == "exec requires a command" {
            "TypeError"
        } else if message == super::ABORTED {
            "AbortError"
        } else {
            "Error"
        };
        // `child.on('error')`: a spawn failure carries its errno code.
        let code = message
            .strip_prefix("spawn ")
            .and_then(|rest| rest.rsplit(' ').next())
            .filter(|code| {
                code.len() > 1
                    && code.starts_with('E')
                    && code.bytes().all(|b| b.is_ascii_uppercase())
            })
            .map(str::to_string);
        WorkerFailure {
            name: name.into(),
            message,
            code,
        }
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
        .map_err(WorkerFailure::of_exec)
    }

    /// A worker's `call` message: an origin method of the host, under the run's signal.
    pub fn call(&self, method: &str, params: &JsGraph) -> Result<JsGraph, WorkerFailure> {
        if let Some(reason) = self.signal.reason() {
            return Err(WorkerFailure::error(reason));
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
    // `AbortSignal.any([signal, finished.signal])`, and the `abort` listener that posts `cancel` to the worker.
    let listener = match signal.reason() {
        Some(reason) => {
            run_signal.cancel_with(reason);
            None
        }
        None => {
            let forward = run_signal.clone();
            let cancelled = sender.clone();
            signal.on_cancel(move |reason| {
                forward.cancel_with(reason);
                let _ = cancelled.send(Event::Cancelled);
            })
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
    let mut stopping: Option<Instant> = None;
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
    terminating: bool,
    stderr: Vec<u8>,
    stderr_closed: bool,
}

struct LocalControl {
    pid: u32,
    grace: Duration,
    state: Arc<(Mutex<ProcessState>, Condvar)>,
}

impl LocalControl {
    fn lock(&self) -> std::sync::MutexGuard<'_, ProcessState> {
        self.state.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl DaemonControl for LocalControl {
    fn terminate(&self) {
        let mut state = self.lock();
        if state.outcome.is_some() || state.terminating {
            return;
        }
        state.terminating = true;
        super::signal_tree(self.pid, false);
        drop(state);
        let (pid, grace, shared) = (self.pid, self.grace, Arc::clone(&self.state));
        std::thread::spawn(move || {
            let (lock, changed) = &*shared;
            let deadline = Instant::now() + grace;
            let mut state = lock.lock().unwrap_or_else(|e| e.into_inner());
            while state.outcome.is_none() {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    super::signal_tree(pid, true);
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
        let mut stderr = child.stderr.take().expect("piped stderr");
        let state: Arc<(Mutex<ProcessState>, Condvar)> = Arc::default();
        let grace = Duration::from_millis(spec.grace_ms);
        let cap = spec.max_stderr_bytes;
        let collected = Arc::clone(&state);
        std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            loop {
                let n = match stderr.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                let mut state = collected.0.lock().unwrap_or_else(|e| e.into_inner());
                state.stderr.extend_from_slice(&buffer[..n]);
                let excess = state.stderr.len().saturating_sub(cap);
                state.stderr.drain(..excess);
            }
            let mut state = collected.0.lock().unwrap_or_else(|e| e.into_inner());
            state.stderr_closed = true;
            collected.1.notify_all();
        });
        let waited = Arc::clone(&state);
        std::thread::spawn(move || {
            let status = child.wait();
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
            state.outcome = Some(
                status
                    .map(|s| (s.code(), super::exit_signal(&s)))
                    .map_err(|e| e.to_string()),
            );
            changed.notify_all();
        });
        Ok(DaemonConnection {
            reader: Box::new(PipeReader(stdout)),
            writer: Box::new(PipeWriter(stdin)),
            control: Arc::new(LocalControl { pid, grace, state }),
        })
    }
}
