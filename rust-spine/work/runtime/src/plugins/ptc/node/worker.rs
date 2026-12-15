//! One managed Node process shared by temporary and owner-retained
//! evaluations (`worker.ts` `ProgramWorker`), with binding validation
//! (`bindings.ts`) and untrusted-result decoding (`protocol.ts`).
//!
//! Every state change runs on the runtime thread: the RPC, output and exit
//! tasks are tokio tasks of the current-thread runtime, and the only
//! foreign-thread work (waiting for the child's exit, the host helper) goes
//! through `offthread::blocking` with plain data.
use super::super::seam::{
    is_reserved_word, PtcBindingNamespace, PtcFailureKind, PtcImage, PtcOutput, PtcProgramFormat, PtcRunFailure,
    PtcRunResult, PtcRunSandbox, PtcRunSpec, PtcRuntimeError, PtcRuntimeErrorCode, RESERVED_BINDING_GLOBALS,
    RESERVED_ERROR_MEMBERS,
};
use super::config::{Mode, NodeConfig};
use super::policy::{Latch, PolicyProcesses};
use super::process::{self, Outcome};
use super::rpc::{FailureKind, Incoming, Rpc};
use super::wire::{self, OutputLedger};
use super::PtcHost;
use crate::plugins::permissions::sandbox::{
    classify_runner_failure, is_runner_spawn_failure, ConfinedArgv, SandboxExecutionPolicy, SandboxMode,
};
use crate::plugins::shell::signal::AbortSignal;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use tokio::io::AsyncReadExt;
use tokio::sync::{oneshot, watch};

/// Wire revision required before the host dispatches program code (`PROGRAM_PROTOCOL_VERSION`).
pub const PROGRAM_PROTOCOL_VERSION: i64 = 5;
/// `RESERVED_PREFIX` of the scoped REPL.
const RESERVED_PREFIX: &str = "__$binding_";

fn identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn invalid(message: String) -> PtcRuntimeError {
    PtcRuntimeError::new(message, PtcRuntimeErrorCode::InvalidArgument)
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_default()
}

/// `validateBindings(request, programFormat)`.
pub fn validate_bindings(
    bindings: &[PtcBindingNamespace],
    format: PtcProgramFormat,
) -> Result<Vec<PtcBindingNamespace>, PtcRuntimeError> {
    let scoped = format == PtcProgramFormat::ScopedRepl;
    let mut seen: Vec<PtcBindingNamespace> = Vec::new();
    for namespace in bindings {
        let global = &namespace.global;
        if !identifier(global) || is_reserved_word(global) || (scoped && global.contains(RESERVED_PREFIX)) {
            return Err(invalid(format!("dsh-ptc-runtime-node: binding global {} is not a usable identifier", quoted(global))));
        }
        if RESERVED_BINDING_GLOBALS.contains(&global.as_str()) {
            return Err(invalid(format!("dsh-ptc-runtime-node: reserved binding global {}", quoted(global))));
        }
        if seen.iter().any(|other| &other.global == global) {
            return Err(invalid(format!("dsh-ptc-runtime-node: duplicate binding global {}", quoted(global))));
        }
        seen.push(namespace.clone());
    }
    let mut classes: Vec<&str> = Vec::new();
    for namespace in bindings {
        let Some(descriptor) = &namespace.error_class else { continue };
        let name = descriptor.name.as_str();
        if !identifier(name) || is_reserved_word(name) || (scoped && name.contains(RESERVED_PREFIX)) {
            return Err(invalid(format!("dsh-ptc-runtime-node: binding error class {} is not a usable identifier", quoted(name))));
        }
        if RESERVED_BINDING_GLOBALS.contains(&name) {
            return Err(invalid(format!("dsh-ptc-runtime-node: reserved binding global {}", quoted(name))));
        }
        if seen.iter().any(|other| other.global == name) || classes.contains(&name) {
            return Err(invalid(format!("dsh-ptc-runtime-node: duplicate injected global {}", quoted(name))));
        }
        let member = descriptor.member_name_property.as_str();
        if member.is_empty() || RESERVED_ERROR_MEMBERS.contains(&member) {
            return Err(invalid(format!(
                "dsh-ptc-runtime-node: binding error member property {} is not usable",
                quoted(member)
            )));
        }
        classes.push(name);
    }
    Ok(seen)
}

/// A decoded program result (`readProgramResult`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProgramRead {
    pub value: Option<Value>,
    pub error: Option<PtcRunFailure>,
    pub output_truncated: bool,
}

/// `readProgramResult(result)`: `Err` for a malformed envelope.
pub fn read_program_result(result: &Value) -> Result<ProgramRead, String> {
    let Some(record) = result.as_object() else { return Err("invalid program result".into()) };
    let truncated = match record.get("outputTruncated") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("invalid program result".into()),
    };
    if let Some(error) = record.get("error") {
        let kind = match error.get("kind").and_then(Value::as_str) {
            Some("exception") => PtcFailureKind::Exception,
            Some("invalid-output") => PtcFailureKind::InvalidOutput,
            Some("output-limit") => PtcFailureKind::OutputLimit,
            _ => return Err("invalid terminal error".into()),
        };
        let Some(message) = error.as_object().and_then(|e| e.get("message")).and_then(Value::as_str) else {
            return Err("invalid terminal error".into());
        };
        return Ok(ProgramRead { value: None, error: Some(PtcRunFailure::new(kind, message)), output_truncated: truncated });
    }
    let Some(value) = record.get("value") else {
        return Ok(ProgramRead { output_truncated: truncated, ..ProgramRead::default() });
    };
    Ok(match wire::decode(value) {
        Some(value) => ProgramRead { value: Some(value), error: None, output_truncated: truncated },
        None => ProgramRead {
            value: None,
            error: Some(PtcRunFailure::new(PtcFailureKind::InvalidOutput, "program completion must be lossless JSON")),
            output_truncated: truncated,
        },
    })
}

struct Finish {
    error: Option<PtcRunFailure>,
    value: Option<Value>,
    discard: bool,
    initialization_incomplete: bool,
}

/// One evaluation's mutable state (`Evaluation`).
struct Evaluation {
    settled: bool,
    completion: Option<Latch<Result<ProgramRead, String>>>,
    data: Value,
    cwd: String,
    bindings: Vec<PtcBindingNamespace>,
    signal_aborted: Box<dyn Fn() -> bool + Send>,
    pending: usize,
    pending_bytes: usize,
    output: Vec<PtcOutput>,
    ledger: OutputLedger,
    finish: Option<oneshot::Sender<Finish>>,
}

impl Evaluation {
    /// `evaluation.settled` as the original's handlers see it: its abort
    /// listener settles the evaluation synchronously when the run's signal
    /// aborts, so an aborted signal counts as settled before the abort
    /// branch of `ProgramWorker::evaluate` runs `finish`. A binding that aborts
    /// the run before it resolves therefore answers "PTC evaluation ended
    /// before the binding completed", as in the original.
    fn ended(&self) -> bool {
        self.settled || (self.signal_aborted)()
    }
}

type Eval = Arc<Mutex<Evaluation>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum StreamState {
    Open,
    Ended,
    Failed,
}

struct Child {
    pid: i32,
    exit: watch::Receiver<Option<Outcome>>,
    streams: [watch::Receiver<StreamState>; 2],
    /// Kills the group if the worker is dropped while the child runs.
    _guard: process::GroupGuard,
}

#[derive(Default)]
struct State {
    closed: bool,
    ready: bool,
    running: bool,
    cleanup_pending: bool,
    pending_initialization: Option<String>,
    stderr: String,
    control_failure: Option<String>,
    exit_outcome: Option<Outcome>,
    images: HashMap<String, Value>,
    confined: Option<ConfinedArgv>,
    rpc: Option<Rpc>,
    child: Option<Child>,
    active: Option<Eval>,
    starting: Option<Latch<()>>,
    termination: Option<Latch<Result<bool, String>>>,
}

/// One managed process; all mutable program state belongs to it alone.
pub struct ProgramWorker {
    me: Weak<ProgramWorker>,
    host: Arc<dyn PtcHost>,
    config: Arc<NodeConfig>,
    mode: Arc<Mode>,
    pub policy: SandboxExecutionPolicy,
    retains_state: bool,
    processes: Arc<PolicyProcesses>,
    registration: Mutex<Option<u64>>,
    cancel: watch::Sender<bool>,
    state: Mutex<State>,
}

fn message_of(text: impl Into<String>) -> String {
    text.into()
}

impl ProgramWorker {
    pub fn new(
        host: Arc<dyn PtcHost>,
        config: Arc<NodeConfig>,
        policy: SandboxExecutionPolicy,
        processes: Arc<PolicyProcesses>,
        mode: Arc<Mode>,
        retains_state: bool,
        pending_initialization: Option<String>,
    ) -> Arc<Self> {
        let worker = Arc::new_cyclic(|me: &Weak<ProgramWorker>| ProgramWorker {
            me: me.clone(),
            host: host.clone(),
            config,
            mode,
            policy: policy.clone(),
            retains_state,
            processes: processes.clone(),
            registration: Mutex::new(None),
            cancel: watch::channel(false).0,
            state: Mutex::new(State { pending_initialization, ..State::default() }),
        });
        let weak = Arc::downgrade(&worker);
        let current = policy.session_id.as_deref().and_then(|id| host.session_mode(id));
        let key = processes.register(
            &policy,
            current,
            Arc::new(move || {
                let worker = weak.upgrade();
                Box::pin(async move {
                    match worker {
                        Some(worker) => worker.dispose().await,
                        None => Ok(()),
                    }
                })
            }),
        );
        *worker.registration.lock().unwrap() = key;
        worker
    }

    fn this(&self) -> Arc<ProgramWorker> {
        self.me.upgrade().expect("live worker")
    }

    pub fn closed(&self) -> bool {
        self.state.lock().unwrap().closed
    }

    /// Whether termination succeeded and this process needs no cleanup retry.
    pub fn cleanup_complete(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.closed && !state.cleanup_pending
    }

    /// `assertIdle()`.
    pub fn assert_idle(&self) -> Result<(), PtcRuntimeError> {
        let state = self.state.lock().unwrap();
        if state.running {
            return Err(PtcRuntimeError::new(
                "persistent PTC does not accept concurrent runs for one state owner",
                PtcRuntimeErrorCode::Conflict,
            ));
        }
        if state.cleanup_pending {
            return Err(PtcRuntimeError::new(
                "persistent PTC environment cleanup is incomplete; release the owner before running another program",
                PtcRuntimeErrorCode::Unavailable,
            ));
        }
        Ok(())
    }

    /// Evaluate a program, retaining this process only for an enabled owner.
    pub async fn run(&self, spec: PtcRunSpec, bindings: Vec<PtcBindingNamespace>) -> PtcRunResult {
        self.state.lock().unwrap().running = true;
        let mut sandbox = PtcRunSandbox { mode: self.policy.mode, denied: false, enforcement: None };
        let mut result = self.evaluate(spec, bindings).await;
        if let Some(confined) = self.state.lock().unwrap().confined.clone() {
            sandbox.enforcement = Some(confined.enforcement);
            sandbox.denied = result.error.as_ref().is_some_and(|error| {
                error.kind != PtcFailureKind::SandboxUnavailable
                    && confined
                        .denial_signatures
                        .iter()
                        .any(|signature| error.message.to_lowercase().contains(&signature.to_lowercase()))
            });
        }
        result.sandbox = Some(sandbox);
        self.state.lock().unwrap().running = false;
        result
    }

    fn message(&self, text: &str) -> String {
        if self.retains_state {
            format!("{text}; retained variables were cleared")
        } else {
            text.to_owned()
        }
    }

    async fn evaluate(&self, spec: PtcRunSpec, bindings: Vec<PtcBindingNamespace>) -> PtcRunResult {
        let mut ledger = OutputLedger::new(self.config.max_output_bytes as i64);
        let exit = self.state.lock().unwrap().exit_outcome.clone();
        if let Some(outcome) = exit {
            let failure = if spec.signal.as_ref().is_some_and(AbortSignal::aborted) {
                PtcRunFailure::new(PtcFailureKind::Abort, self.message("execution canceled"))
            } else {
                PtcRunFailure::new(PtcFailureKind::WorkerExit, self.message(&self.exit_message(&outcome)))
            };
            if let Err(error) = self.terminate().await {
                return ledger.failure(&[], PtcRunFailure::new(PtcFailureKind::WorkerExit, format!("managed process cleanup failed: {error}")));
            }
            return ledger.failure(&[], failure);
        }
        self.state.lock().unwrap().stderr.clear();
        let (finish_tx, mut finish_rx) = oneshot::channel();
        let namespaces: Vec<Value> = bindings
            .iter()
            .map(|binding| {
                let mut entry = json!({
                    "global": binding.global,
                    "names": binding.functions.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(),
                });
                if let Some(class) = &binding.error_class {
                    entry["errorClass"] = json!({"name": class.name, "memberNameProperty": class.member_name_property});
                }
                entry
            })
            .collect();
        let mut data = Map::new();
        data.insert("code".into(), "".into());
        data.insert("programFormat".into(), self.mode.format.as_str().into());
        data.insert("retainsState".into(), self.retains_state.into());
        if let Some(initialization) = &self.state.lock().unwrap().pending_initialization {
            data.insert("initialization".into(), initialization.clone().into());
        }
        data.insert("maxOutputBytes".into(), json!(self.config.max_output_bytes as i64));
        data.insert("discardCompletion".into(), spec.discard_completion.into());
        data.insert("namespaces".into(), Value::Array(namespaces));
        let signal = spec.signal.clone();
        let evaluation: Eval = Arc::new(Mutex::new(Evaluation {
            settled: false,
            completion: None,
            data: Value::Object(data),
            cwd: spec.cwd.clone(),
            bindings,
            signal_aborted: Box::new(move || signal.as_ref().is_some_and(AbortSignal::aborted)),
            pending: 0,
            pending_bytes: 0,
            output: Vec::new(),
            ledger: OutputLedger::new(self.config.max_output_bytes as i64),
            finish: Some(finish_tx),
        }));
        self.state.lock().unwrap().active = Some(evaluation.clone());
        let abort_message = |spec: &PtcRunSpec| {
            if self.retains_state {
                "execution canceled".to_owned()
            } else {
                spec.signal.as_ref().and_then(AbortSignal::reason).map_or_else(|| "undefined".into(), |r| r.display())
            }
        };
        if spec.signal.as_ref().is_some_and(AbortSignal::aborted) {
            let started = evaluation.lock().unwrap().completion.is_some();
            self.finish(&evaluation, Some(PtcRunFailure::new(PtcFailureKind::Abort, abort_message(&spec))), None, !started);
        } else {
            // Strip types in a task of its own, so the deadline and the abort
            // wait below are armed while the host helper works.
            let worker = self.this();
            let evaluation = evaluation.clone();
            let source = self.mode_strip_source(&spec.program);
            let cwd = spec.cwd.clone();
            tokio::spawn(async move {
                let stripped = super::carrier::strip_types(source).await;
                if evaluation.lock().unwrap().ended() || worker.closed() {
                    return;
                }
                // Termination awaits only the launch, never the helper: the
                // latch is installed with no await after the closed check.
                let latch = Latch::new();
                worker.state.lock().unwrap().starting = Some(latch.clone());
                match stripped {
                    Ok(Ok(code)) => {
                        let code = worker.mode_strip_result(code);
                        evaluation.lock().unwrap().data["code"] = Value::String(code);
                        let ready = worker.state.lock().unwrap().ready;
                        if ready {
                            worker.dispatch(&evaluation);
                        } else if let Err((kind, message)) = worker.start(&cwd).await {
                            worker.fail(kind, &message);
                        }
                    }
                    Ok(Err(message)) => {
                        // A parse failure before startup has no process state to retain.
                        let ready = worker.state.lock().unwrap().ready;
                        worker.finish(&evaluation, Some(PtcRunFailure::new(PtcFailureKind::Exception, message)), None, !ready);
                    }
                    Err(message) => {
                        worker.finish(&evaluation, Some(PtcRunFailure::new(PtcFailureKind::WorkerExit, message)), None, true);
                    }
                }
                latch.set(());
            });
        }
        let deadline = spec.timeout_ms.map(|ms| tokio::time::Instant::now() + std::time::Duration::from_millis(ms as u64));
        let finished = loop {
            tokio::select! {
                finished = &mut finish_rx => break finished.expect("evaluation finish"),
                _ = async { tokio::time::sleep_until(deadline.expect("deadline")).await }, if deadline.is_some() => {
                    let started = evaluation.lock().unwrap().completion.is_some();
                    let phase = if started { "during execution" } else { "before code started" };
                    let message = format!("execution timed out {phase} ({}ms)", crate::scalar_ops::number_text(spec.timeout_ms.unwrap_or(0.0)));
                    self.finish(&evaluation, Some(PtcRunFailure::new(PtcFailureKind::Timeout, message)), None, !started);
                }
                _ = process::aborted(&spec.signal) => {
                    let started = evaluation.lock().unwrap().completion.is_some();
                    self.finish(&evaluation, Some(PtcRunFailure::new(PtcFailureKind::Abort, abort_message(&spec))), None, !started);
                }
            }
        };
        let result = self.cleanup(&evaluation, finished).await;
        self.state.lock().unwrap().active = None;
        let _ = &mut ledger;
        result
    }

    /// Function bodies are stripped inside an async wrapper (`STRIP_PREFIX`/`STRIP_SUFFIX`).
    fn mode_strip_source(&self, program: &str) -> String {
        if self.mode.format == PtcProgramFormat::FunctionBody {
            format!("{STRIP_PREFIX}{program}{STRIP_SUFFIX}")
        } else {
            program.to_owned()
        }
    }

    fn mode_strip_result(&self, stripped: String) -> String {
        if self.mode.format == PtcProgramFormat::FunctionBody {
            // UTF-16 slicing of the original: the wrapper is ASCII, so byte offsets agree.
            let end = stripped.len().saturating_sub(STRIP_SUFFIX.len());
            stripped.get(STRIP_PREFIX.len()..end).unwrap_or_default().to_owned()
        } else {
            stripped
        }
    }

    async fn cleanup(&self, evaluation: &Eval, finished: Finish) -> PtcRunResult {
        let Finish { mut error, value, discard, initialization_incomplete } = finished;
        let interrupted = error.as_ref().is_some_and(|e| matches!(e.kind, PtcFailureKind::Timeout | PtcFailureKind::Abort));
        let mut preserved = self.retains_state && !initialization_incomplete && !discard;
        if preserved && interrupted {
            preserved = self.interrupt_evaluation(evaluation).await;
        }
        let mut drained = Ok(true);
        if !preserved {
            drained = self.terminate().await;
        }
        if interrupted && self.retains_state {
            if let Some(error) = &mut error {
                error.message = format!(
                    "{}; retained variables were {}",
                    error.message,
                    if preserved { "preserved" } else { "cleared" }
                );
            }
        }
        let mut guard = evaluation.lock().unwrap();
        let output = std::mem::take(&mut guard.output);
        let ledger = &mut guard.ledger;
        match drained {
            Err(failure) => ledger.failure(
                &output,
                PtcRunFailure::new(PtcFailureKind::WorkerExit, format!("managed process cleanup failed: {failure}")),
            ),
            Ok(false) => ledger.failure(
                &output,
                PtcRunFailure::new(PtcFailureKind::WorkerExit, "managed process exited but its output did not drain cleanly"),
            ),
            Ok(true) => match error {
                Some(error) => ledger.failure(&output, error),
                None => ledger.success(&output, value),
            },
        }
    }

    /// `finish(error, value, discard)`: the first terminal event settles the evaluation.
    fn finish(&self, evaluation: &Eval, error: Option<PtcRunFailure>, value: Option<Value>, discard: bool) {
        let mut guard = evaluation.lock().unwrap();
        if guard.settled {
            return;
        }
        guard.settled = true;
        let initialization_incomplete = self.state.lock().unwrap().pending_initialization.is_some();
        let error = error.map(|mut error| {
            if initialization_incomplete && error.kind == PtcFailureKind::Exception {
                error.message = self.message(&error.message);
            }
            error
        });
        if let Some(sender) = guard.finish.take() {
            let _ = sender.send(Finish { error, value, discard, initialization_incomplete });
        }
    }

    /// `interruptEvaluation`: true once the child confirms settlement in time.
    async fn interrupt_evaluation(&self, evaluation: &Eval) -> bool {
        let (rpc, closed) = {
            let state = self.state.lock().unwrap();
            (state.rpc.clone(), state.closed)
        };
        let completion = evaluation.lock().unwrap().completion.clone();
        let (Some(rpc), Some(completion)) = (rpc, completion) else { return false };
        if rpc.closed() || closed {
            return false;
        }
        rpc.event("revoke", vec![]);
        let mut cancel = self.cancel.subscribe();
        let grace = std::time::Duration::from_millis(self.config.stop_grace_ms as u64);
        tokio::select! {
            settled = tokio::time::timeout(grace, completion.wait()) => {
                matches!(settled, Ok(Ok(_))) && !*self.cancel.borrow()
            }
            _ = cancel.wait_for(|cancelled| *cancelled) => false,
        }
    }

    /// Cancel active work and await termination and output drainage.
    pub async fn dispose(&self) -> Result<(), String> {
        let active = self.state.lock().unwrap().active.clone();
        if let Some(active) = active {
            self.finish(&active, Some(PtcRunFailure::new(PtcFailureKind::Abort, "PTC environment disposed")), None, true);
        }
        self.terminate().await.map(|_| ())
    }

    /// Terminate the process; resolve to whether its output drained cleanly.
    fn terminate(&self) -> impl std::future::Future<Output = Result<bool, String>> + Send + 'static {
        let latch = {
            let mut state = self.state.lock().unwrap();
            match &state.termination {
                Some(latch) => {
                    let latch = latch.clone();
                    return futures_wait(latch);
                }
                None => {
                    state.closed = true;
                    state.images.clear();
                    state.cleanup_pending = true;
                    let latch = Latch::new();
                    state.termination = Some(latch.clone());
                    if let Some(rpc) = &state.rpc {
                        rpc.close();
                    }
                    latch
                }
            }
        };
        let _ = self.cancel.send(true);
        let worker = self.this();
        let settle = latch.clone();
        tokio::spawn(async move {
            let starting = worker.state.lock().unwrap().starting.clone();
            if let Some(starting) = starting {
                starting.wait().await;
            }
            let child = worker.state.lock().unwrap().child.as_ref().map(|child| (child.pid, child.exit.clone(), child.streams.clone()));
            let drained = match child {
                None => true,
                Some((pid, mut exit, streams)) => {
                    process::terminate(pid, &mut exit, worker.config.grace_ms).await;
                    let grace = worker.config.grace_ms;
                    let [stdout, stderr] = streams;
                    let (a, b) = tokio::join!(drain(stdout, grace), drain(stderr, grace));
                    a && b
                }
            };
            let key = worker.registration.lock().unwrap().take();
            worker.processes.unregister(key);
            worker.state.lock().unwrap().cleanup_pending = false;
            if !drained {
                worker.host.warn("Node process exited but its output did not drain cleanly".into());
            }
            settle.set(Ok(drained));
        });
        futures_wait(latch)
    }

    fn fail(&self, kind: PtcFailureKind, text: &str) {
        let (active, closed) = {
            let state = self.state.lock().unwrap();
            (state.active.clone(), state.closed)
        };
        match active {
            Some(active) => self.finish(&active, Some(PtcRunFailure::new(kind, self.message(text))), None, true),
            None => {
                if !closed {
                    self.host.warn(text.to_owned());
                }
                let host = self.host.clone();
                let termination = self.terminate();
                tokio::spawn(async move {
                    if let Err(error) = termination.await {
                        host.warn(error);
                    }
                });
            }
        }
    }

    fn truncate_output(&self, evaluation: &Eval) {
        let mut guard = evaluation.lock().unwrap();
        guard.ledger.truncated = true;
        let state = self.state.lock().unwrap();
        if guard.ended() || state.closed {
            return;
        }
        if let Some(rpc) = state.rpc.as_ref().filter(|rpc| !rpc.closed()) {
            rpc.event("discardOutput", vec![]);
        }
    }

    fn admit(&self, evaluation: &Eval, entry: PtcOutput) {
        let overflowed = {
            let mut guard = evaluation.lock().unwrap();
            if guard.ledger.truncated {
                return;
            }
            let guard = &mut *guard;
            !guard.ledger.admit(entry, &mut guard.output)
        };
        if overflowed {
            self.truncate_output(evaluation);
        }
    }

    fn dispatch(&self, evaluation: &Eval) {
        let Some(rpc) = self.state.lock().unwrap().rpc.clone() else { return };
        let latch: Latch<Result<ProgramRead, String>> = Latch::new();
        let (cwd, data) = {
            let mut guard = evaluation.lock().unwrap();
            guard.completion = Some(latch.clone());
            (guard.cwd.clone(), guard.data.clone())
        };
        let worker = self.this();
        let evaluation = evaluation.clone();
        tokio::spawn(async move {
            let read = rpc.call("run", vec![Value::String(cwd), data]).await.and_then(|value| read_program_result(&value));
            latch.set(read.clone());
            match read {
                Ok(read) => {
                    if evaluation.lock().unwrap().ended() {
                        return;
                    }
                    if worker.state.lock().unwrap().pending_initialization.is_some() && read.error.is_none() {
                        worker.fail(PtcFailureKind::Protocol, "environment initialization completed without Host acceptance");
                        return;
                    }
                    if read.output_truncated {
                        worker.truncate_output(&evaluation);
                    }
                    // Raw stdio can be queued beside the RPC result on separate pipes.
                    tokio::task::yield_now().await;
                    worker.finish(&evaluation, read.error, read.value, false);
                }
                Err(error) => {
                    let current = worker.state.lock().unwrap().active.clone();
                    let same = current.as_ref().is_some_and(|current| Arc::ptr_eq(current, &evaluation));
                    if same && !evaluation.lock().unwrap().ended() && !rpc.closed() {
                        worker.fail(PtcFailureKind::Protocol, &error);
                    }
                }
            }
        });
    }

    fn with_control_failure(&self, text: String) -> String {
        match &self.state.lock().unwrap().control_failure {
            None => text,
            Some(failure) => format!("{text}; control channel failed: {failure}"),
        }
    }

    fn exit_message(&self, outcome: &Outcome) -> String {
        let stderr = self.state.lock().unwrap().stderr.clone();
        let code = outcome.exit_code.map_or_else(|| "null".into(), |code| code.to_string());
        let signal = outcome.signal.clone().unwrap_or_else(|| "null".into());
        let tail = if stderr.is_empty() { String::new() } else { format!(": {stderr}") };
        self.with_control_failure(format!("Node process exited ({code}, signal {signal}){tail}"))
    }

    fn register_image(&self, image: &PtcImage) -> Value {
        let id = crate::plugins::new_id();
        self.state.lock().unwrap().images.insert(id.clone(), image.attachment.clone());
        json!({
            "kind": "image",
            "id": id,
            "attachmentId": image.attachment["attachmentId"],
            "path": image.path,
            "width": image.attachment["width"],
            "height": image.attachment["height"],
        })
    }

    async fn start(&self, cwd: &str) -> Result<(), (PtcFailureKind, String)> {
        let worker_exit = |message: String| (PtcFailureKind::WorkerExit, message);
        let executable = super::carrier::resolve_executable(&self.config.launch.executable).map_err(worker_exit)?;
        if self.closed() {
            return Ok(());
        }
        let bootstrap = match &self.config.launch.bootstrap_path {
            Some(path) => path.clone(),
            None => super::carrier::bootstrap_path().map_err(worker_exit)?.to_string_lossy().into_owned(),
        };
        let argv = vec![
            executable,
            format!("--max-old-space-size={}", self.config.max_old_generation_size_mb as i64),
            "--experimental-vm-modules".into(),
            bootstrap,
            (self.config.max_message_bytes as i64).to_string(),
        ];
        let confined = if self.policy.mode == SandboxMode::DangerFullAccess {
            None
        } else {
            let signal = self.cancel.subscribe();
            let signal = {
                let (sender, receiver) = watch::channel(*signal.borrow());
                let mut source = signal;
                tokio::spawn(async move {
                    if source.wait_for(|cancelled| *cancelled).await.is_ok() {
                        let _ = sender.send(true);
                    }
                });
                receiver
            };
            match self.host.confine(argv.clone(), self.policy.clone(), Some(signal)).await {
                Ok(confined) => Some(confined),
                Err(error) => {
                    let kind = if error.name == "SandboxUnavailableError" {
                        PtcFailureKind::SandboxUnavailable
                    } else {
                        PtcFailureKind::WorkerExit
                    };
                    return Err((kind, error.message));
                }
            }
        };
        self.state.lock().unwrap().confined = confined.clone();
        if self.closed() {
            return Ok(());
        }
        let launch = confined.as_ref().map_or(&argv, |confined| &confined.argv);
        let spawned = match process::spawn(launch.clone(), cwd.to_owned()).await {
            Ok(spawned) => spawned,
            Err(error) => {
                let runner = confined.as_ref().and_then(|c| c.argv.first()).map(String::as_str);
                let kind = if confined.is_some() && is_runner_spawn_failure(&error.failure, runner, cwd) {
                    PtcFailureKind::SandboxUnavailable
                } else {
                    PtcFailureKind::WorkerExit
                };
                return Err((kind, self.with_control_failure(error.message)));
            }
        };
        let process::Spawned { pid, stdout, stderr, control, exit, guard } = spawned;
        let (out_state, out_watch) = watch::channel(StreamState::Open);
        let (err_state, err_watch) = watch::channel(StreamState::Open);
        // Own the process before anything can fail, so cleanup terminates it.
        self.state.lock().unwrap().child = Some(Child { pid, exit: exit.clone(), streams: [out_watch, err_watch], _guard: guard });
        let (Some(stdout), Some(stderr), Some(control)) = (stdout, stderr, control) else {
            let _ = out_state.send(StreamState::Failed);
            let _ = err_state.send(StreamState::Failed);
            return Err(worker_exit("subprocess provider did not supply the requested control and output pipes".into()));
        };
        let (rpc, incoming) = Rpc::start(control, self.config.max_message_bytes as usize);
        self.state.lock().unwrap().rpc = Some(rpc.clone());
        let worker = self.this();
        tokio::spawn(read_stream(Arc::downgrade(&worker), stdout, false, out_state));
        tokio::spawn(read_stream(Arc::downgrade(&worker), stderr, true, err_state));
        tokio::spawn(route(worker.clone(), rpc, incoming));
        let cwd = cwd.to_owned();
        tokio::spawn(async move {
            let mut exit = exit;
            let outcome = process::exited(&mut exit).await;
            worker.state.lock().unwrap().exit_outcome = Some(outcome.clone());
            let streams = worker.state.lock().unwrap().child.as_ref().map(|child| child.streams.clone());
            if let Some([stdout, stderr]) = streams {
                let grace = worker.config.grace_ms;
                let _ = tokio::join!(drain(stdout, grace), drain(stderr, grace));
            }
            // The RPC result can already be queued when process exit arrives.
            tokio::task::yield_now().await;
            if !worker.closed() {
                let (confined, stderr) = {
                    let state = worker.state.lock().unwrap();
                    (state.confined.clone(), state.stderr.clone())
                };
                let runner_failure = confined.as_ref().is_some_and(|confined| {
                    let code = outcome.exit_code.and_then(|code| i32::try_from(code).ok());
                    classify_runner_failure(code, &stderr, &confined.runner_failure_rules).is_some()
                });
                let kind = if runner_failure { PtcFailureKind::SandboxUnavailable } else { PtcFailureKind::WorkerExit };
                let message = worker.exit_message(&outcome);
                worker.fail(kind, &message);
            }
            let _ = cwd;
        });
        Ok(())
    }

    fn on_output(&self, text: String, stderr: bool) {
        let active = {
            let mut state = self.state.lock().unwrap();
            if stderr {
                let max = self.config.max_output_bytes as usize;
                state.stderr.push_str(&text);
                if state.stderr.len() > max {
                    let mut cut = state.stderr.len() - max;
                    while !state.stderr.is_char_boundary(cut) {
                        cut += 1;
                    }
                    state.stderr.drain(..cut);
                }
            }
            state.active.clone()
        };
        if let Some(active) = active {
            self.admit(&active, PtcOutput::Text(text));
        }
    }

    /// One call or event from the child (`HostMethods`).
    fn handle(&self, rpc: &Rpc, id: Option<Value>, method: &str, args: Vec<Value>) {
        if rpc.closed() {
            return;
        }
        let (ready, active, initializing) = {
            let state = self.state.lock().unwrap();
            (state.ready, state.active.clone(), state.pending_initialization.is_some())
        };
        let refuse = |message: &str| {
            // A rejected wire call closes its endpoint before birpc can answer it.
            self.fail(PtcFailureKind::Protocol, message);
            rpc.close();
        };
        let reply = |result: Result<Value, String>| {
            if let Some(id) = &id {
                rpc.reply(id, result);
            }
        };
        match method {
            "ready" => {
                if args.first().and_then(Value::as_i64) != Some(PROGRAM_PROTOCOL_VERSION) || !args.first().is_some_and(Value::is_number) {
                    self.fail(PtcFailureKind::Protocol, "bootstrap protocol mismatch; upgrade launch.bootstrapPath with the host");
                    return reply(Ok(Value::Null));
                }
                let Some(active) = active.filter(|_| !ready) else {
                    self.fail(PtcFailureKind::Protocol, "duplicate program readiness");
                    return reply(Ok(Value::Null));
                };
                self.state.lock().unwrap().ready = true;
                self.dispatch(&active);
                reply(Ok(Value::Null))
            }
            "initialized" => {
                let Some(active) = active.filter(|_| ready && initializing) else {
                    return refuse("unexpected environment initialization acknowledgement");
                };
                let ended = {
                    active.lock().unwrap().ended()
                };
                if ended {
                    return reply(Err("PTC evaluation ended before initialization completed".into()));
                }
                self.state.lock().unwrap().pending_initialization = None;
                reply(Ok(Value::Null))
            }
            "log" => {
                let text = args.first().and_then(Value::as_str).map(str::to_owned);
                let (Some(active), Some(text), true) = (active, text, ready) else {
                    self.fail(PtcFailureKind::Protocol, "invalid program log");
                    return reply(Ok(Value::Null));
                };
                if !active.lock().unwrap().ended() {
                    self.admit(&active, PtcOutput::Text(text));
                }
                reply(Ok(Value::Null))
            }
            "image" => {
                let image = args
                    .first()
                    .and_then(Value::as_str)
                    .and_then(|id| self.state.lock().unwrap().images.get(id).cloned());
                let (Some(active), Some(image), true) = (active, image, ready) else {
                    self.fail(PtcFailureKind::Protocol, "invalid program image");
                    return reply(Ok(Value::Null));
                };
                if !active.lock().unwrap().ended() {
                    self.admit(&active, PtcOutput::Image(image));
                }
                reply(Ok(Value::Null))
            }
            "outputLimit" => {
                let Some(active) = active.filter(|_| ready) else {
                    self.fail(PtcFailureKind::Protocol, "idle PTC output limit");
                    return reply(Ok(Value::Null));
                };
                self.truncate_output(&active);
                reply(Ok(Value::Null))
            }
            "invoke" => {
                let Some(evaluation) = active.filter(|_| ready) else {
                    return refuse("binding call arrived without an active PTC evaluation");
                };
                if evaluation.lock().unwrap().ended() {
                    return reply(Err("PTC evaluation ended before the binding completed".into()));
                }
                let global = args.first().and_then(Value::as_str).unwrap_or_default().to_owned();
                let name = args.get(1).and_then(Value::as_str).unwrap_or_default().to_owned();
                let wire_args = args.get(2).cloned().unwrap_or(Value::Null);
                let function = {
                    let guard = evaluation.lock().unwrap();
                    guard
                        .bindings
                        .iter()
                        .find(|binding| binding.global == global)
                        .and_then(|binding| binding.function(&name).cloned())
                };
                if !self.mode.retains_state && function.is_none() {
                    return refuse("program requested an undeclared binding");
                }
                let Some(decoded) = wire::decode(&wire_args) else {
                    return refuse("binding arguments must be lossless JSON");
                };
                let Some(id) = id else { return };
                let bytes = wire_args.to_string().len();
                {
                    let mut guard = evaluation.lock().unwrap();
                    if guard.pending as f64 >= self.config.max_pending_calls
                        || (guard.pending_bytes + bytes) as f64 > self.config.max_message_bytes
                    {
                        drop(guard);
                        return refuse("pending binding calls exceed configured limits");
                    }
                    guard.pending += 1;
                    guard.pending_bytes += bytes;
                }
                let worker = self.this();
                let rpc = rpc.clone();
                tokio::spawn(async move {
                    let outcome = match function {
                        None => Err("binding is unavailable in this evaluation; reacquire the current tool".to_owned()),
                        Some(function) => match function(decoded).await {
                            Err(error) => Err(error),
                            Ok(resolution) => {
                                if !wire::is_lossless(&resolution.value) {
                                    Err("binding resolution must be lossless JSON".to_owned())
                                } else {
                                    let encoded = wire::encode(&resolution.value, &mut |image| worker.register_image(image));
                                    let mut result = json!({"value": encoded});
                                    if let Some(text) = resolution.inspection {
                                        result["inspection"] = Value::String(text);
                                    }
                                    Ok(result)
                                }
                            }
                        },
                    };
                    let settled = {
                        let mut guard = evaluation.lock().unwrap();
                        guard.pending -= 1;
                        guard.pending_bytes -= bytes;
                        guard.ended()
                    };
                    // A late binding result must not fill the pipe shared with the next evaluation.
                    let outcome = if settled {
                        Err("PTC evaluation ended before the binding completed".to_owned())
                    } else {
                        outcome
                    };
                    rpc.reply(&id, outcome);
                });
            }
            other => {
                if id.is_some() {
                    reply(Err(format!("[birpc] function \"{other}\" not found")));
                }
            }
        }
    }
}

const STRIP_PREFIX: &str = "async function __dsh_program__() {\n";
const STRIP_SUFFIX: &str = "\n}";

fn futures_wait(latch: Latch<Result<bool, String>>) -> impl std::future::Future<Output = Result<bool, String>> + Send + 'static {
    async move { latch.wait().await }
}

/// `drainOutput(stream, graceMs)`: whether the stream ended without error in time.
async fn drain(mut stream: watch::Receiver<StreamState>, grace_ms: f64) -> bool {
    let grace = std::time::Duration::from_millis(grace_ms as u64);
    match tokio::time::timeout(grace, stream.wait_for(|state| *state != StreamState::Open)).await {
        Ok(Ok(state)) => *state == StreamState::Ended,
        _ => false,
    }
}

/// Stream one output pipe into the active evaluation as UTF-8 text.
async fn read_stream(
    worker: Weak<ProgramWorker>,
    mut pipe: process::OutputPipe,
    stderr: bool,
    state: watch::Sender<StreamState>,
) {
    let mut decoder = Utf8Stream::default();
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        match pipe.read(&mut chunk).await {
            Ok(0) => {
                let rest = decoder.finish();
                if let (false, Some(worker)) = (rest.is_empty(), worker.upgrade()) {
                    worker.on_output(rest, stderr);
                }
                let _ = state.send(StreamState::Ended);
                return;
            }
            Ok(n) => {
                let text = decoder.push(&chunk[..n]);
                if let (false, Some(worker)) = (text.is_empty(), worker.upgrade()) {
                    worker.on_output(text, stderr);
                }
            }
            Err(error) => {
                if let Some(worker) = worker.upgrade() {
                    worker.fail(PtcFailureKind::WorkerExit, &message_of(error.to_string()));
                }
                let _ = state.send(StreamState::Failed);
                return;
            }
        }
    }
}

/// Route the child's calls and the endpoint's closure.
async fn route(worker: Arc<ProgramWorker>, rpc: Rpc, mut incoming: tokio::sync::mpsc::UnboundedReceiver<Incoming>) {
    while let Some(message) = incoming.recv().await {
        match message {
            Incoming::Call { id, method, args } => worker.handle(&rpc, id, &method, args),
            Incoming::Failed { kind, message } => {
                if kind == FailureKind::Protocol {
                    worker.fail(PtcFailureKind::Protocol, &message);
                } else {
                    if kind == FailureKind::Io {
                        worker.state.lock().unwrap().control_failure = Some(message);
                    }
                    tokio::task::yield_now().await;
                    let child = {
                        let state = worker.state.lock().unwrap();
                        (!state.closed && state.exit_outcome.is_none())
                            .then(|| state.child.as_ref().map(|child| (child.pid, child.exit.clone())))
                            .flatten()
                    };
                    if let Some((pid, mut exit)) = child {
                        let grace = worker.config.grace_ms;
                        tokio::spawn(async move { process::terminate(pid, &mut exit, grace).await });
                    }
                }
                break;
            }
        }
    }
}

/// Node's streaming UTF-8 decoding (`setEncoding('utf8')`): incomplete
/// sequences wait for the next chunk; invalid bytes become U+FFFD.
#[derive(Default)]
pub struct Utf8Stream {
    pending: Vec<u8>,
}

impl Utf8Stream {
    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut out = String::new();
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(text) => {
                    out.push_str(text);
                    self.pending.clear();
                    return out;
                }
                Err(error) => {
                    let valid = error.valid_up_to();
                    out.push_str(std::str::from_utf8(&self.pending[..valid]).expect("valid prefix"));
                    match error.error_len() {
                        None => {
                            self.pending.drain(..valid);
                            return out;
                        }
                        Some(len) => {
                            out.push('\u{fffd}');
                            self.pending.drain(..valid + len);
                        }
                    }
                }
            }
        }
    }

    pub fn finish(&mut self) -> String {
        if self.pending.is_empty() {
            String::new()
        } else {
            self.pending.clear();
            "\u{fffd}".into()
        }
    }
}
