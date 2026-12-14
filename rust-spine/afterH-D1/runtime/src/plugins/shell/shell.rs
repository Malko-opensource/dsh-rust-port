//! The `shell` capability seam (packages/shell/shell): the executor service
//! definition, its request/spec/result vocabulary, the live execution handle
//! every executor returns, and the shared exit-status marker parse.
use super::collector::{CollectedOutput, OutputRead, OutputReader};
use super::signal::AbortSignal;
use super::subprocess::{ErrorValue, Rejection};
use crate::plugin_host::BoxFuture;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

pub use crate::plugins::permissions::{SandboxExecutionPolicy, SandboxMode};

/// Sandbox facts for one run, present iff a sandboxing executor handled it (`ShellSandboxInfo`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShellSandboxInfo {
    pub mode: SandboxMode,
    pub denied: bool,
    pub enforcement: Option<String>,
    pub runner_failed: Option<bool>,
}

/// Deadline policy at `timeoutMs` expiry (`ShellExpiryPolicy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expiry {
    Kill,
    None,
}

/// A caller's execution request (`ShellExecRequest`).
#[derive(Clone, Debug, Default)]
pub struct ShellExecRequest {
    pub command: String,
    pub workdir: Option<String>,
    pub timeout_ms: Option<f64>,
    pub on_expiry: Option<Expiry>,
    pub stdout_max_bytes: Option<f64>,
    pub signal: Option<AbortSignal>,
    pub stdin: Option<String>,
    /// Ordinary entries merged before `dsh_env`, in insertion order.
    pub env: Option<Vec<(String, String)>>,
    /// Managed `DSH_*` snapshot merged last.
    pub dsh_env: Option<BTreeMap<String, String>>,
    pub sandbox_policy: Option<SandboxExecutionPolicy>,
}

/// A resolved execution spec (`ShellExecSpec`).
#[derive(Clone, Debug)]
pub struct ShellExecSpec {
    pub command: String,
    pub workdir: String,
    pub timeout_ms: f64,
    pub on_expiry: Expiry,
    pub stdout_max_bytes: f64,
    pub signal: Option<AbortSignal>,
    pub stdin: Option<String>,
    pub env: Option<Vec<(String, String)>>,
    pub dsh_env: Option<BTreeMap<String, String>>,
    pub sandbox_policy: Option<SandboxExecutionPolicy>,
}

/// The outcome of a foreground run (`ShellRunResult`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShellRunResult {
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub aborted: bool,
    pub timeout_ms: f64,
    pub stdout: CollectedOutput,
    pub stderr: CollectedOutput,
    pub sandbox: Option<ShellSandboxInfo>,
}

/// Lifecycle of a process handle (`ShellProcessStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessStatus {
    Running,
    Completed,
    Killed,
}

/// One consuming read (`ShellProcessRead`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShellProcessRead {
    pub delta: String,
    pub lossy: bool,
    pub stdout_spill_path: Option<String>,
    pub stderr_spill_path: Option<String>,
}

/// The first-cause classification a result projection reports.
pub type Classify = Arc<dyn Fn() -> (bool, bool) + Send + Sync>;

pub(super) struct ProcessState {
    pub status: ProcessStatus,
    pub exit_code: Option<i64>,
    pub signal: Option<String>,
    pub sandbox: Option<ShellSandboxInfo>,
    pub stdout_offset: u64,
    pub stderr_offset: u64,
    /// `{ error, note }` once the provider rejected without an outcome.
    pub provider_failure: Option<(Rejection, String)>,
    pub provider_failure_reported: bool,
}

pub(super) struct ExecutionInner {
    pub state: Mutex<ProcessState>,
    pub stdout: Arc<dyn OutputReader>,
    pub stderr: Arc<dyn OutputReader>,
    pub settled: watch::Sender<bool>,
    pub terminate: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    pub classify: Classify,
    pub timeout_ms: f64,
    pub result: tokio::sync::OnceCell<Result<ShellRunResult, Rejection>>,
    /// The subclass projection over the base result (`decorateResult`).
    pub decorate: Mutex<Option<ResultMap>>,
}

/// One projection of the foreground result, applied once when it is first read.
pub type ResultMap =
    Box<dyn FnOnce(Result<ShellRunResult, Rejection>) -> Result<ShellRunResult, Rejection> + Send>;

/// The live execution handle (`ShellExecution`, which extends `ShellProcess`).
#[derive(Clone)]
pub struct ShellExecution {
    pub(super) inner: Arc<ExecutionInner>,
}

/// The observed stderr reader: the provider-failure note replaces the stream once the provider rejected.
struct ObservedStderr {
    inner: std::sync::Weak<ExecutionInner>,
    stderr: Arc<dyn OutputReader>,
}

impl OutputReader for ObservedStderr {
    fn read_from(&self, from_byte: u64) -> OutputRead {
        let note = self.inner.upgrade().and_then(|inner| {
            inner
                .state
                .lock()
                .unwrap()
                .provider_failure
                .as_ref()
                .map(|(_, note)| note.clone())
        });
        match note {
            None => self.stderr.read_from(from_byte),
            Some(note) => {
                let bytes = note.as_bytes();
                let start = (from_byte as usize).min(bytes.len());
                OutputRead {
                    text: String::from_utf8_lossy(&bytes[start..]).into_owned(),
                    next_offset: bytes.len() as u64,
                    lossy: false,
                    spill_path: None,
                }
            }
        }
    }
}

impl ShellExecution {
    pub(super) fn new(
        stdout: Arc<dyn OutputReader>,
        stderr: Arc<dyn OutputReader>,
        terminate: Option<Arc<dyn Fn() + Send + Sync>>,
        classify: Classify,
        timeout_ms: f64,
    ) -> Self {
        Self {
            inner: Arc::new(ExecutionInner {
                state: Mutex::new(ProcessState {
                    status: ProcessStatus::Running,
                    exit_code: None,
                    signal: None,
                    sandbox: None,
                    stdout_offset: 0,
                    stderr_offset: 0,
                    provider_failure: None,
                    provider_failure_reported: false,
                }),
                stdout,
                stderr,
                settled: watch::channel(false).0,
                terminate: Mutex::new(terminate),
                classify,
                timeout_ms,
                result: tokio::sync::OnceCell::new(),
                decorate: Mutex::new(None),
            }),
        }
    }

    pub fn status(&self) -> ProcessStatus {
        self.inner.state.lock().unwrap().status
    }

    pub fn exit_code(&self) -> Option<i64> {
        self.inner.state.lock().unwrap().exit_code
    }

    pub fn signal(&self) -> Option<String> {
        self.inner.state.lock().unwrap().signal.clone()
    }

    pub fn sandbox(&self) -> Option<ShellSandboxInfo> {
        self.inner.state.lock().unwrap().sandbox.clone()
    }

    /// Stamp sandbox facts (subclasses, before `done` resolves).
    pub fn set_sandbox(&self, sandbox: Option<ShellSandboxInfo>) {
        self.inner.state.lock().unwrap().sandbox = sandbox;
    }

    /// Resolves when the process settles; never rejects.
    pub async fn done(&self) {
        let mut settled = self.inner.settled.subscribe();
        let _ = settled.wait_for(|settled| *settled).await;
    }

    pub fn is_settled(&self) -> bool {
        *self.inner.settled.borrow()
    }

    /// Non-consuming reader over captured stdout.
    pub fn observed_stdout(&self) -> Arc<dyn OutputReader> {
        self.inner.stdout.clone()
    }

    /// Non-consuming reader over captured stderr (the provider note after a rejected spawn).
    pub fn observed_stderr(&self) -> Arc<dyn OutputReader> {
        Arc::new(ObservedStderr {
            inner: Arc::downgrade(&self.inner),
            stderr: self.inner.stderr.clone(),
        })
    }

    /// Consuming read since the previous one, stderr in a marked section (`readOutput`).
    pub fn read_output(&self) -> ShellProcessRead {
        let mut state = self.inner.state.lock().unwrap();
        let out = self.inner.stdout.read_from(state.stdout_offset);
        let err = self.inner.stderr.read_from(state.stderr_offset);
        state.stdout_offset = out.next_offset;
        state.stderr_offset = err.next_offset;
        let failure = match &state.provider_failure {
            Some((_, note)) if !state.provider_failure_reported => {
                let note = note.clone();
                state.provider_failure_reported = true;
                note
            }
            _ => String::new(),
        };
        let failure_separator = if !err.text.is_empty() && !err.text.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        let err_text = if failure.is_empty() {
            err.text.clone()
        } else {
            format!("{}{failure_separator}{failure}", err.text)
        };
        let separator = if !out.text.is_empty() && !out.text.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        let delta = if err_text.is_empty() {
            out.text.clone()
        } else {
            format!("{}{separator}[stderr]\n{err_text}", out.text)
        };
        ShellProcessRead {
            delta,
            lossy: out.lossy || err.lossy,
            stdout_spill_path: out.spill_path,
            stderr_spill_path: err.spill_path,
        }
    }

    /// Terminate the managed range; false once finished (idempotent).
    pub fn kill(&self) -> bool {
        let terminate = {
            let mut state = self.inner.state.lock().unwrap();
            if state.status != ProcessStatus::Running {
                return false;
            }
            state.status = ProcessStatus::Killed;
            self.inner.terminate.lock().unwrap().clone()
        };
        if let Some(terminate) = terminate {
            terminate();
        }
        true
    }

    /// Decorate the foreground projection in place, memoized once: the handle
    /// keeps its identity (`decorateResult`). A later decoration wraps the
    /// earlier one.
    pub fn decorate_result(&self, map: ResultMap) {
        let mut slot = self.inner.decorate.lock().unwrap();
        *slot = Some(match slot.take() {
            None => map,
            Some(base) => Box::new(move |result| map(base(result))),
        });
    }

    /// The foreground projection: settles at close; rejects only for provider failures.
    pub async fn result(&self) -> Result<ShellRunResult, Rejection> {
        self.inner
            .result
            .get_or_init(|| async {
                self.done().await;
                let base = {
                    let state = self.inner.state.lock().unwrap();
                    if let Some((error, _)) = &state.provider_failure {
                        Err(error.clone())
                    } else {
                        let (timed_out, aborted) = (self.inner.classify)();
                        Ok(ShellRunResult {
                            exit_code: state.exit_code,
                            signal: state.signal.clone(),
                            timed_out,
                            aborted,
                            timeout_ms: self.inner.timeout_ms,
                            stdout: final_output(self.inner.stdout.as_ref()),
                            stderr: final_output(self.inner.stderr.as_ref()),
                            sandbox: state.sandbox.clone(),
                        })
                    }
                };
                let decorate = self.inner.decorate.lock().unwrap().take();
                match decorate {
                    Some(map) => map(base),
                    None => base,
                }
            })
            .await
            .clone()
    }
}

/// Project a settled reader into the final collected shape (`finalOutput`).
pub fn final_output(reader: &dyn OutputReader) -> CollectedOutput {
    let read = reader.read_from(0);
    CollectedOutput {
        text: read.text,
        truncated: read.lossy,
        spill_path: read.spill_path,
    }
}

/// The executor service (`ShellExecutor`), provided as `ctx.shell`.
pub trait ShellExecutor: Send + Sync {
    /// The default sandbox mode this executor applies, when it confines.
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        None
    }
    /// Apply implementation-owned defaults and caps.
    fn resolve(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue>;
    /// Prepare and spawn the command under its resolved deadline.
    fn execute(&self, spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>>;
}

/// The value provided as `ctx.shell`.
pub struct ShellService(pub Arc<dyn ShellExecutor>);

impl ShellService {
    /// The bridge to provide `ctx.shell` with: its projection is the
    /// original's `ctx.shell.sandboxMode` member read.
    pub fn bridge(service: &Arc<ShellService>) -> Arc<dyn crate::plugin_host::ServiceBridge> {
        Arc::new(ShellBridge(service.clone()))
    }
}

/// `ctx.shell` seen from expressions and the permission presets:
/// `{ "sandboxMode": "<mode>" }`, the field absent for an unconfined executor.
struct ShellBridge(Arc<ShellService>);

impl crate::plugin_host::ServiceBridge for ShellBridge {
    fn project(&self) -> Option<serde_json::Value> {
        let mut view = serde_json::Map::new();
        if let Some(mode) = self.0 .0.sandbox_mode() {
            view.insert("sandboxMode".into(), mode.as_str().into());
        }
        Some(serde_json::Value::Object(view))
    }
}

/// The recovered exit status of a rendered result (`ParsedExitStatus`).
#[derive(Clone, Debug, PartialEq)]
pub enum ExitStatus {
    /// `Number(digits)`: a JavaScript number, so huge markers stay finite floats.
    Code(f64),
    Signal(String),
}

/// Split a rendered shell-tool result into its body and exit status (`parseExitStatus`).
pub fn parse_exit_status(text: &str) -> (String, ExitStatus) {
    if text.ends_with(']') {
        if let Some(start) = text.rfind("\n[killed by signal: ") {
            let inner = &text[start + "\n[killed by signal: ".len()..text.len() - 1];
            if !inner.is_empty() && !inner.contains([']', '\n']) {
                return (text[..start].to_owned(), ExitStatus::Signal(inner.to_owned()));
            }
        }
        if let Some(start) = text.rfind("\n[exit code: ") {
            let inner = &text[start + "\n[exit code: ".len()..text.len() - 1];
            if !inner.is_empty() && inner.bytes().all(|byte| byte.is_ascii_digit()) {
                let code = inner.parse::<f64>().unwrap_or(f64::INFINITY);
                return (text[..start].to_owned(), ExitStatus::Code(code));
            }
        }
    }
    (text.to_owned(), ExitStatus::Code(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Confining(Option<SandboxMode>);
    impl ShellExecutor for Confining {
        fn sandbox_mode(&self) -> Option<SandboxMode> {
            self.0
        }
        fn resolve(&self, _request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
            Err(ErrorValue::error("unused"))
        }
        fn execute(&self, _spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>> {
            Box::pin(async { Err(Rejection::Error(ErrorValue::error("unused"))) })
        }
    }

    // The presets read `ctx.shell.sandboxMode` through the bridge projection.
    #[test]
    fn projects_the_sandbox_mode_for_the_presets() {
        let confined = Arc::new(ShellService(Arc::new(Confining(Some(SandboxMode::WorkspaceWrite)))));
        assert_eq!(
            ShellService::bridge(&confined).project(),
            Some(serde_json::json!({"sandboxMode": "workspace-write"}))
        );
        let local = Arc::new(ShellService(Arc::new(Confining(None))));
        assert_eq!(ShellService::bridge(&local).project(), Some(serde_json::json!({})));
    }

    // packages/shell/shell/tests/render.spec.ts
    #[test]
    fn parse_exit_status_matches_the_marker_contract() {
        assert_eq!(parse_exit_status("hello\n"), ("hello\n".into(), ExitStatus::Code(0.0)));
        // `Number("99999999999999999999")` stays a finite float, not a saturated integer.
        assert_eq!(
            parse_exit_status("x\n[exit code: 99999999999999999999]"),
            ("x".into(), ExitStatus::Code(1e20))
        );
        assert_eq!(
            parse_exit_status("partial\n[exit code: 2]"),
            ("partial".into(), ExitStatus::Code(2.0))
        );
        assert_eq!(
            parse_exit_status("out\n[timed out after 5ms]\n[killed by signal: SIGTERM]"),
            ("out\n[timed out after 5ms]".into(), ExitStatus::Signal("SIGTERM".into()))
        );
        assert_eq!(
            parse_exit_status("[exit code: 2]"),
            ("[exit code: 2]".into(), ExitStatus::Code(0.0))
        );
        assert_eq!(
            parse_exit_status("x\n[exit code: 1]\nmore"),
            ("x\n[exit code: 1]\nmore".into(), ExitStatus::Code(0.0))
        );
    }
}
