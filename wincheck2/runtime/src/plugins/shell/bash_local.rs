//! `@deepseek-ai/dsh-bash-local` (packages/shell/bash-local): the local bash
//! executor over `ctx.subprocess`. Public commands run as `bash -c` in a
//! provider-managed range; this executor owns command defaulting, deadlines
//! and first-cause classification, the model-friendly terminal environment,
//! and the stdout/stderr merge of background reads.
//!
//! [`LocalBashExecutor::execute_argv`] is the reusable mechanics the
//! sandboxing and PowerShell executors build on (`executeArgv` with its
//! `onStarted` and `onProcessDone` hooks).
use super::collector::{EmptyReader, OutputReader};
use super::shell::{
    Classify, Expiry, ProcessStatus, ShellExecRequest, ShellExecSpec, ShellExecution,
    ShellExecutor, ShellService,
};
use super::signal::{clamp_timeout, deadline, timeout_of, AbortController, AbortSignal, MAX_TIMER_DELAY_MS};
use super::subprocess::{
    Collect, ErrorValue, Outcome, Rejection, SpawnSpec, StdinMode, SubprocessHandle,
    SubprocessService,
};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// Model-friendly terminal overrides (`ENV_OVERRIDES`), merged first.
pub const ENV_OVERRIDES: [(&str, &str); 4] = [
    ("NO_COLOR", "1"),
    ("TERM", "dumb"),
    ("PAGER", "cat"),
    ("GIT_PAGER", "cat"),
];

const DEFAULT_GRACE_MS: f64 = 3_000.0;
const DEFAULT_MAX_SPILL_BYTES: f64 = 64.0 * 1024.0 * 1024.0;

/// Validated configuration with live budgets (`Config`). The original's
/// values are `Volatile`: a settings change reaches the next command.
#[derive(Clone, Debug, PartialEq)]
pub struct BashConfig {
    pub cwd: Option<String>,
    pub timeout_ms: f64,
    pub max_timeout_ms: f64,
    pub max_output_bytes: f64,
    pub max_spill_bytes: f64,
    pub grace_ms: f64,
}

impl Default for BashConfig {
    fn default() -> Self {
        Self {
            cwd: None,
            timeout_ms: 120_000.0,
            max_timeout_ms: 600_000.0,
            max_output_bytes: 64_000.0,
            max_spill_bytes: DEFAULT_MAX_SPILL_BYTES,
            grace_ms: DEFAULT_GRACE_MS,
        }
    }
}

fn number(config: &Value, key: &str, default: f64) -> Result<f64, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_f64()
            .ok_or_else(|| format!("expected number at {key} but got {value}")),
    }
}

impl BashConfig {
    /// Parse the plugin configuration with the original schema defaults.
    pub fn from_value(config: &Value, defaults: BashConfig) -> Result<Self, String> {
        Ok(Self {
            cwd: match config.get("cwd") {
                None | Some(Value::Null) => defaults.cwd,
                Some(Value::String(cwd)) => Some(cwd.clone()),
                Some(other) => return Err(format!("expected string at cwd but got {other}")),
            },
            timeout_ms: number(config, "timeoutMs", defaults.timeout_ms)?,
            max_timeout_ms: number(config, "maxTimeoutMs", defaults.max_timeout_ms)?,
            max_output_bytes: number(config, "maxOutputBytes", defaults.max_output_bytes)?,
            max_spill_bytes: number(config, "maxSpillBytes", defaults.max_spill_bytes)?,
            grace_ms: number(config, "graceMs", defaults.grace_ms)?,
        })
    }
}

fn assert_positive_finite(prefix: &str, name: &str, value: f64) -> Result<(), ErrorValue> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ErrorValue::error(format!(
            "{prefix}: {name} must be a positive finite number"
        )));
    }
    Ok(())
}

/// Reject a resolved section the executor cannot run with (`assertServiceableBashConfig`).
pub fn assert_serviceable(prefix: &str, config: &BashConfig) -> Result<(), ErrorValue> {
    assert_positive_finite(prefix, "timeoutMs", config.timeout_ms)?;
    assert_positive_finite(prefix, "maxTimeoutMs", config.max_timeout_ms)?;
    assert_positive_finite(prefix, "maxOutputBytes", config.max_output_bytes)?;
    assert_positive_finite(prefix, "maxSpillBytes", config.max_spill_bytes)?;
    assert_positive_finite(prefix, "graceMs", config.grace_ms)?;
    if config.grace_ms > MAX_TIMER_DELAY_MS {
        return Err(ErrorValue::error(format!(
            "{prefix}: graceMs must be no greater than {}",
            MAX_TIMER_DELAY_MS as u64
        )));
    }
    Ok(())
}

/// Explicit argv, or preparation under the execution's cancellation signal.
pub enum ArgvSource {
    Argv(Vec<String>),
    Prepare(Box<dyn FnOnce(AbortSignal) -> BoxFuture<'static, Result<Vec<String>, Rejection>> + Send>),
}

/// Settlement hook (`onProcessDone`): the handle, its retained stderr, whether the provider rejected, and why.
pub type ProcessDone = Arc<dyn Fn(&ShellExecution, &str, bool, Option<&Rejection>) + Send + Sync>;

/// Install provider facts synchronously before the handle can settle (`onStarted`).
pub type Started = Box<dyn FnOnce(&ShellExecution) + Send>;

/// The local bash executor (`LocalBashExecutor`).
#[derive(Clone)]
pub struct LocalBashExecutor {
    subprocess: Arc<SubprocessService>,
    config: Arc<Mutex<BashConfig>>,
    /// Error-message prefix (`bash-local`; `pwsh-local` reuses the mechanics).
    prefix: &'static str,
    /// Deadline code classified as this executor's timeout.
    timeout_code: &'static str,
    /// Terminal overrides merged first into every child environment.
    env_overrides: &'static [(&'static str, &'static str)],
}

impl LocalBashExecutor {
    pub fn new(subprocess: Arc<SubprocessService>, config: BashConfig) -> Self {
        Self::with_identity(subprocess, config, "bash-local", "BASH_TIMEOUT", &ENV_OVERRIDES)
    }

    pub fn with_identity(
        subprocess: Arc<SubprocessService>,
        config: BashConfig,
        prefix: &'static str,
        timeout_code: &'static str,
        env_overrides: &'static [(&'static str, &'static str)],
    ) -> Self {
        Self {
            subprocess,
            config: Arc::new(Mutex::new(config)),
            prefix,
            timeout_code,
            env_overrides,
        }
    }

    pub fn config(&self) -> BashConfig {
        self.config.lock().unwrap().clone()
    }

    /// Change the live budgets (the original's volatile settings).
    pub fn set_config(&self, config: BashConfig) {
        *self.config.lock().unwrap() = config;
    }

    /// `resolve` with this executor's prefix, shared by subclasses.
    pub fn resolve_request(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
        let config = self.config();
        assert_serviceable(self.prefix, &config)?;
        let timeout_ms = clamp_timeout(
            request.timeout_ms,
            config.timeout_ms,
            config.max_timeout_ms,
            &format!("{}: request.timeoutMs", self.prefix),
        )
        .map_err(ErrorValue::error)?;
        let stdout_max_bytes = request.stdout_max_bytes.unwrap_or(config.max_output_bytes);
        assert_positive_finite(self.prefix, "request.stdoutMaxBytes", stdout_max_bytes)?;
        let workdir = match request.workdir.or(config.cwd) {
            Some(workdir) => workdir,
            None => std::env::current_dir()
                .map(|cwd| cwd.to_string_lossy().into_owned())
                .map_err(|error| ErrorValue::error(error.to_string()))?,
        };
        Ok(ShellExecSpec {
            command: request.command,
            workdir,
            timeout_ms,
            on_expiry: request.on_expiry.unwrap_or(Expiry::Kill),
            stdout_max_bytes,
            signal: request.signal,
            stdin: request.stdin,
            env: request.env,
            dsh_env: request.dsh_env,
            sandbox_policy: request.sandbox_policy,
        })
    }

    /// Map one spec and argv onto a fully specified spawn (`spawnSpec`).
    fn spawn_spec(&self, spec: &ShellExecSpec, argv: Vec<String>, signal: Option<AbortSignal>) -> SpawnSpec {
        let config = self.config();
        let spill = Some(config.max_spill_bytes as u64);
        // One explicit env map: terminal overrides, then the caller's env, then the trusted dshEnv.
        let mut env: Vec<(String, Option<String>)> = Vec::new();
        let mut set = |key: &str, value: &str| {
            env.retain(|(existing, _)| existing != key);
            env.push((key.to_owned(), Some(value.to_owned())));
        };
        for (key, value) in self.env_overrides {
            set(key, value);
        }
        for (key, value) in spec.env.iter().flatten() {
            set(key, value);
        }
        for (key, value) in spec.dsh_env.iter().flatten() {
            set(key, value);
        }
        SpawnSpec {
            argv,
            cwd: spec.workdir.clone(),
            stdin: match &spec.stdin {
                Some(data) => StdinMode::Data(data.clone()),
                None => StdinMode::Ignore,
            },
            stdout: Collect {
                max_bytes: spec.stdout_max_bytes as u64,
                spill_max_bytes: spill,
            },
            stderr: Collect {
                max_bytes: config.max_output_bytes as u64,
                spill_max_bytes: spill,
            },
            grace_ms: config.grace_ms,
            signal,
            env,
        }
    }

    /// Execute an explicit argv (or a preparation) with this executor's
    /// lifecycle, environment, output, deadline and cancellation semantics.
    pub async fn execute_argv(
        &self,
        spec: ShellExecSpec,
        argv: ArgvSource,
        on_started: Option<Started>,
        on_process_done: Option<ProcessDone>,
    ) -> Result<ShellExecution, Rejection> {
        // Deadline wiring by expiry policy.
        let (spawn_signal, classify, guard): (Option<AbortSignal>, Classify, Option<super::signal::Deadline>) =
            match spec.on_expiry {
                Expiry::Kill => {
                    let fused = deadline(spec.signal.as_ref(), spec.timeout_ms, self.timeout_code)
                        .map_err(|error| Rejection::Error(ErrorValue::error(error)))?;
                    let signal = fused.signal.clone();
                    let code = self.timeout_code;
                    let observed = signal.clone();
                    let classify: Classify = Arc::new(move || {
                        let timed_out = timeout_of(&observed, code).is_some();
                        (timed_out, observed.aborted() && !timed_out)
                    });
                    (Some(signal), classify, Some(fused))
                }
                Expiry::None => {
                    let observed = spec.signal.clone();
                    let classify: Classify = Arc::new(move || {
                        (false, observed.as_ref().is_some_and(AbortSignal::aborted))
                    });
                    (spec.signal.clone(), classify, None)
                }
            };

        let mut preparation_timed_out = false;
        let argv = match argv {
            ArgvSource::Argv(argv) => argv,
            ArgvSource::Prepare(prepare) => {
                let signal = spawn_signal.clone().unwrap_or_else(AbortSignal::never);
                let prepared = if let Some(reason) = signal.reason() {
                    Err(Rejection::Aborted(reason))
                } else {
                    tokio::select! {
                        prepared = prepare(signal.clone()) => match signal.reason() {
                            Some(reason) => Err(Rejection::Aborted(reason)),
                            None => prepared,
                        },
                        reason = signal.wait() => Err(Rejection::Aborted(reason)),
                    }
                };
                match prepared {
                    Ok(argv) => argv,
                    Err(error) => {
                        if !(classify)().0 {
                            drop(guard);
                            return Err(error);
                        }
                        preparation_timed_out = true;
                        Vec::new()
                    }
                }
            }
        };

        // A synchronous spawn throw settles like an asynchronous rejection.
        let mut running: Option<SubprocessHandle> = None;
        let mut sync_spawn_error: Option<ErrorValue> = None;
        if !preparation_timed_out {
            match self
                .subprocess
                .0
                .spawn(self.spawn_spec(&spec, argv, spawn_signal.clone()))
            {
                Ok(handle) => running = Some(handle),
                Err(error) => sync_spawn_error = Some(error),
            }
        }
        let (stdout, stderr): (Arc<dyn OutputReader>, Arc<dyn OutputReader>) = match &running {
            Some(handle) => (handle.stdout.clone(), handle.stderr.clone()),
            None => (Arc::new(EmptyReader), Arc::new(EmptyReader)),
        };
        let terminate: Option<Arc<dyn Fn() + Send + Sync>> = running.clone().map(|handle| {
            Arc::new(move || handle.terminate()) as Arc<dyn Fn() + Send + Sync>
        });
        let process = ShellExecution::new(stdout, stderr, terminate, classify, spec.timeout_ms);

        // Facts go in before the settlement task can observe the handle.
        if !preparation_timed_out {
            if let Some(started) = on_started {
                started(&process);
            }
        }
        let settle_process = process.clone();
        let raw_stderr = process.inner.stderr.clone();
        let had_handle = running.is_some();
        tokio::spawn(async move {
            let spawned: Result<Outcome, Rejection> = if preparation_timed_out {
                Ok(Outcome {
                    exit_code: None,
                    signal: None,
                })
            } else if let Some(handle) = running {
                handle.done().await
            } else {
                Err(Rejection::Error(sync_spawn_error.expect("spawn failure")))
            };
            let aborted = spawn_signal.as_ref().is_some_and(AbortSignal::aborted);
            let process = settle_process;
            match spawned {
                Ok(outcome) => {
                    {
                        let mut state = process.inner.state.lock().unwrap();
                        // Any signal termination is killed, including a command signaling itself.
                        if state.status == ProcessStatus::Running {
                            state.status = if aborted || outcome.signal.is_some() {
                                ProcessStatus::Killed
                            } else {
                                ProcessStatus::Completed
                            };
                        }
                        state.exit_code = outcome.exit_code;
                        state.signal = outcome.signal;
                    }
                    if let Some(hook) = &on_process_done {
                        hook(&process, &raw_stderr.read_from(0).text, false, None);
                    }
                }
                Err(error) => {
                    let own_termination = had_handle
                        && (process.status() == ProcessStatus::Killed || aborted);
                    if own_termination {
                        process.inner.state.lock().unwrap().status = ProcessStatus::Killed;
                        if let Some(hook) = &on_process_done {
                            hook(&process, &raw_stderr.read_from(0).text, false, None);
                        }
                    } else {
                        // Provider failures settle as killed and surface on stderr for every reader.
                        let note = format!(
                            "subprocess failed before reporting an outcome: {}",
                            error.display()
                        );
                        {
                            let mut state = process.inner.state.lock().unwrap();
                            state.status = ProcessStatus::Killed;
                            state.provider_failure = Some((error.clone(), note.clone()));
                        }
                        if let Some(hook) = &on_process_done {
                            hook(&process, &note, true, Some(&error));
                        }
                    }
                }
            }
            drop(guard);
            process.inner.settled.send_replace(true);
        });
        Ok(process)
    }
}

impl ShellExecutor for LocalBashExecutor {
    fn resolve(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
        self.resolve_request(request)
    }

    fn execute(&self, spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>> {
        let this = self.clone();
        Box::pin(async move {
            let argv = vec!["bash".into(), "-c".into(), spec.command.clone()];
            this.execute_argv(spec, ArgvSource::Argv(argv), None, None).await
        })
    }
}

/// A fresh controller-owned signal (`new AbortController().signal`).
pub fn fresh_signal() -> (AbortController, AbortSignal) {
    let controller = AbortController::new();
    let signal = controller.signal();
    (controller, signal)
}

struct BashLocalPlugin;

impl Plugin for BashLocalPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-bash-local"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subprocess"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let subprocess = ctx
            .get::<SubprocessService>("subprocess")
            .ok_or("the subprocess service is unavailable")?;
        let config = BashConfig::from_value(&config, BashConfig::default())?;
        let executor = LocalBashExecutor::new(subprocess, config);
        let service = Arc::new(ShellService(Arc::new(executor)));
        ctx.provide("shell", service.clone(), Some(ShellService::bridge(&service)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-bash-local").then(|| Arc::new(BashLocalPlugin) as Arc<dyn Plugin>)
}

#[cfg(all(test, unix))]
mod tests {
    // packages/shell/bash-local/tests/executor.spec.ts
    use super::super::signal::{AbortReason};
    use super::super::subprocess::LocalSubprocess;
    use super::*;
    use std::time::Duration;

    fn executor(config: BashConfig) -> LocalBashExecutor {
        LocalBashExecutor::new(
            Arc::new(SubprocessService(LocalSubprocess::new())),
            BashConfig {
                grace_ms: 200.0,
                ..config
            },
        )
    }

    fn request(command: &str) -> ShellExecRequest {
        ShellExecRequest {
            command: command.into(),
            ..ShellExecRequest::default()
        }
    }

    async fn run(bash: &LocalBashExecutor, request: ShellExecRequest) -> super::super::shell::ShellRunResult {
        let spec = bash.resolve(request).unwrap();
        bash.execute(spec).await.unwrap().result().await.unwrap()
    }

    async fn read_until(process: &ShellExecution, expected: &str) -> String {
        let mut all = String::new();
        for _ in 0..250 {
            all += &process.read_output().delta;
            if all.contains(expected) {
                return all;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("process output did not include {expected:?}; accumulated {all:?}");
    }

    #[tokio::test]
    async fn resolves_with_output_and_the_effective_timeout() {
        let bash = executor(BashConfig {
            timeout_ms: 5_000.0,
            ..BashConfig::default()
        });
        let result = run(&bash, request("echo hi")).await;
        assert_eq!(result.exit_code, Some(0));
        assert_eq!(result.signal, None);
        assert_eq!(result.stdout.text, "hi\n");
        assert!(!result.stdout.truncated);
        assert_eq!(result.stderr.text, "");
        assert!(!result.timed_out && !result.aborted);
        assert_eq!(result.timeout_ms, 5_000.0);
    }

    #[tokio::test]
    async fn uses_config_cwd_overridable_per_call_and_caps_timeouts() {
        let dir = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(dir.path()).unwrap();
        let bash = executor(BashConfig {
            cwd: Some(real.to_string_lossy().into_owned()),
            ..BashConfig::default()
        });
        assert_eq!(run(&bash, request("pwd")).await.stdout.text.trim(), real.to_string_lossy());
        let mut other = request("pwd");
        other.workdir = Some("/".into());
        assert_eq!(run(&bash, other).await.stdout.text.trim(), "/");
        let capped = executor(BashConfig {
            max_timeout_ms: 1_000.0,
            ..BashConfig::default()
        });
        let mut long = request("true");
        long.timeout_ms = Some(999_999.0);
        assert_eq!(capped.resolve(long).unwrap().timeout_ms, 1_000.0);
    }

    #[tokio::test]
    async fn rejects_unusable_config_and_invalid_overrides() {
        let bash = executor(BashConfig {
            timeout_ms: -1.0,
            ..BashConfig::default()
        });
        assert_eq!(
            bash.resolve(request("true")).unwrap_err().message,
            "bash-local: timeoutMs must be a positive finite number"
        );
        let bash = executor(BashConfig::default());
        bash.set_config(BashConfig {
            grace_ms: MAX_TIMER_DELAY_MS + 1.0,
            ..BashConfig::default()
        });
        assert_eq!(
            bash.resolve(request("true")).unwrap_err().message,
            "bash-local: graceMs must be no greater than 2147483647"
        );
        let bash = executor(BashConfig::default());
        let mut bad = request("true");
        bad.timeout_ms = Some(f64::NAN);
        assert_eq!(
            bash.resolve(bad).unwrap_err().message,
            "bash-local: request.timeoutMs must be a positive finite number"
        );
        let mut bad = request("true");
        bad.stdout_max_bytes = Some(0.0);
        assert_eq!(
            bash.resolve(bad).unwrap_err().message,
            "bash-local: request.stdoutMaxBytes must be a positive finite number"
        );
    }

    #[tokio::test]
    async fn defaults_stdout_max_bytes_and_lets_foreground_raise_stdout_only() {
        let bash = executor(BashConfig {
            max_output_bytes: 8.0,
            ..BashConfig::default()
        });
        assert_eq!(bash.resolve(request("true")).unwrap().stdout_max_bytes, 8.0);
        let mut wide = request("printf 0123456789abcdef; printf 0123456789abcdef >&2");
        wide.stdout_max_bytes = Some(64.0);
        let result = run(&bash, wide).await;
        assert_eq!(result.stdout.text, "0123456789abcdef");
        assert!(!result.stdout.truncated);
        assert_eq!(result.stderr.text, "89abcdef");
        assert!(result.stderr.truncated);
        assert!(result.stderr.spill_path.is_some());
    }

    #[tokio::test]
    async fn per_call_timeout_kills_on_expiry_and_abort_propagates() {
        let bash = executor(BashConfig::default());
        let mut slow = request("sleep 10");
        slow.timeout_ms = Some(100.0);
        let result = run(&bash, slow).await;
        assert!(result.timed_out && !result.aborted);
        assert_eq!(result.signal.as_deref(), Some("SIGTERM"));
        assert_eq!(result.timeout_ms, 100.0);

        let controller = AbortController::new();
        let mut cancelled = request("sleep 10");
        cancelled.signal = Some(controller.signal());
        let spec = bash.resolve(cancelled).unwrap();
        let execution = bash.execute(spec).await.unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        controller.abort(AbortReason::Other("stop".into()));
        let result = execution.result().await.unwrap();
        assert!(result.aborted && !result.timed_out);
        assert_eq!(execution.status(), ProcessStatus::Killed);
    }

    #[tokio::test]
    async fn classifies_a_self_killed_command_as_neither_timed_out_nor_aborted() {
        let bash = executor(BashConfig::default());
        let result = run(&bash, request("kill -TERM $$")).await;
        assert_eq!(result.signal.as_deref(), Some("SIGTERM"));
        assert!(!result.timed_out && !result.aborted);
    }

    #[tokio::test]
    async fn rejects_on_spawn_failure_with_a_bad_workdir() {
        let bash = executor(BashConfig::default());
        let mut bad = request("true");
        bad.workdir = Some("/definitely/not/a/dir".into());
        let spec = bash.resolve(bad).unwrap();
        let execution = bash.execute(spec).await.unwrap();
        let Err(Rejection::Error(error)) = execution.result().await else {
            panic!("expected rejection")
        };
        assert_eq!(error.code.as_deref(), Some("ENOENT"));
        assert_eq!(execution.status(), ProcessStatus::Killed);
        let read = execution.read_output();
        assert_eq!(
            read.delta,
            "[stderr]\nsubprocess failed before reporting an outcome: Error: spawn bash ENOENT"
        );
        assert_eq!(execution.read_output().delta, "");
    }

    #[tokio::test]
    async fn threads_stdin_env_and_dsh_env_and_scrubs_ambient_dsh() {
        std::env::set_var("DSH_SHELL_PORT_AMBIENT", "stale");
        let bash = executor(BashConfig::default());
        let mut piped = request("cat; printf '|%s|%s|%s|%s' \"$EXTRA\" \"$DSH_SESSION_ID\" \"$DSH_SHELL_PORT_AMBIENT\" \"$TERM\"");
        piped.stdin = Some("from stdin".into());
        piped.env = Some(vec![("EXTRA".into(), "x".into()), ("DSH_SESSION_ID".into(), "loser".into())]);
        piped.dsh_env = Some([("DSH_SESSION_ID".to_owned(), "s-1".to_owned())].into());
        let spec = bash.resolve(piped).unwrap();
        assert_eq!(spec.stdin.as_deref(), Some("from stdin"));
        let result = bash.execute(spec).await.unwrap().result().await.unwrap();
        assert_eq!(result.stdout.text, "from stdin|x|s-1||dumb");
        let plain = bash.resolve(request("true")).unwrap();
        assert!(plain.stdin.is_none() && plain.env.is_none() && plain.dsh_env.is_none());
    }

    #[tokio::test]
    async fn read_output_is_consuming_marks_stderr_and_separates_sections() {
        let bash = executor(BashConfig::default());
        // The separator is decided per read (as in the original), so the test
        // waits on the non-consuming readers until both chunks are captured,
        // reads once, and only then lets the command print "c" (a gate file).
        let dir = tempfile::tempdir().unwrap();
        let gate = dir.path().join("gate");
        let command = format!(
            "printf a; printf b >&2; while [ ! -e '{}' ]; do sleep 0.02; done; echo c",
            gate.display()
        );
        let mut spec = bash.resolve(request(&command)).unwrap();
        spec.on_expiry = Expiry::None;
        let process = bash.execute(spec).await.unwrap();
        let (stdout, stderr) = (process.observed_stdout(), process.observed_stderr());
        for _ in 0..500 {
            if stdout.read_from(0).text == "a" && stderr.read_from(0).text == "b" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(process.read_output().delta, "a\n[stderr]\nb");
        assert_eq!(process.read_output().delta, "");
        std::fs::write(&gate, "").unwrap();
        process.done().await;
        assert_eq!(process.read_output().delta, "c\n");
        assert_eq!(process.read_output().delta, "");
        assert_eq!(process.status(), ProcessStatus::Completed);

        let mut only_err = bash.resolve(request("printf e >&2")).unwrap();
        only_err.on_expiry = Expiry::None;
        let process = bash.execute(only_err).await.unwrap();
        process.done().await;
        assert_eq!(process.read_output().delta, "[stderr]\ne");
    }

    #[tokio::test]
    async fn read_output_flags_lossy_reads_and_reports_spill_paths() {
        let bash = executor(BashConfig {
            max_output_bytes: 16.0,
            ..BashConfig::default()
        });
        let mut spec = bash
            .resolve(request("head -c 100 /dev/zero | tr '\\0' x; head -c 100 /dev/zero | tr '\\0' y >&2"))
            .unwrap();
        spec.on_expiry = Expiry::None;
        let process = bash.execute(spec).await.unwrap();
        process.done().await;
        let read = process.read_output();
        assert!(read.lossy);
        let stdout = read.stdout_spill_path.expect("stdout spill");
        let stderr = read.stderr_spill_path.expect("stderr spill");
        assert_eq!(std::fs::read_to_string(stdout).unwrap(), "x".repeat(100));
        assert_eq!(std::fs::read_to_string(stderr).unwrap(), "y".repeat(100));
    }

    #[tokio::test]
    async fn kill_requests_termination_once_and_escalates_for_term_trappers() {
        let bash = executor(BashConfig::default());
        let mut spec = bash.resolve(request("trap '' TERM; echo ready; while true; do sleep 0.05; done")).unwrap();
        spec.on_expiry = Expiry::None;
        let process = bash.execute(spec).await.unwrap();
        read_until(&process, "ready").await;
        assert!(process.kill());
        assert!(!process.kill());
        process.done().await;
        assert_eq!(process.status(), ProcessStatus::Killed);
        assert_eq!(process.signal().as_deref(), Some("SIGKILL"));

        let mut quick = bash.resolve(request("true")).unwrap();
        quick.on_expiry = Expiry::None;
        let process = bash.execute(quick).await.unwrap();
        process.done().await;
        assert!(!process.kill());
        assert_eq!(process.status(), ProcessStatus::Completed);
    }

    #[tokio::test]
    async fn a_self_signal_exit_settles_killed_and_observed_readers_do_not_consume() {
        let bash = executor(BashConfig::default());
        let mut spec = bash.resolve(request("echo out; kill -TERM $$")).unwrap();
        spec.on_expiry = Expiry::None;
        let process = bash.execute(spec).await.unwrap();
        process.done().await;
        assert_eq!(process.status(), ProcessStatus::Killed);
        assert_eq!(process.observed_stdout().read_from(0).text, "out\n");
        assert_eq!(process.observed_stdout().read_from(2).text, "t\n");
        assert_eq!(process.read_output().delta, "out\n");
    }

    #[tokio::test]
    async fn no_deadline_projection_classifies_clean_then_aborted() {
        let bash = executor(BashConfig::default());
        let mut spec = bash.resolve(request("true")).unwrap();
        spec.on_expiry = Expiry::None;
        spec.timeout_ms = 1.0;
        let result = bash.execute(spec).await.unwrap().result().await.unwrap();
        assert!(!result.timed_out && !result.aborted);
        let controller = AbortController::new();
        let mut spec = bash.resolve(request("sleep 5")).unwrap();
        spec.on_expiry = Expiry::None;
        spec.signal = Some(controller.signal());
        let execution = bash.execute(spec).await.unwrap();
        controller.abort(AbortReason::Other("stop".into()));
        let result = execution.result().await.unwrap();
        assert!(!result.timed_out && result.aborted);
    }

    #[tokio::test]
    async fn a_preparation_timeout_yields_a_settled_empty_handle() {
        let bash = executor(BashConfig::default());
        let mut spec = bash.resolve(request("true")).unwrap();
        spec.timeout_ms = 30.0;
        let prepare = ArgvSource::Prepare(Box::new(|_signal| {
            Box::pin(async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok(vec!["true".to_owned()])
            })
        }));
        let execution = bash.execute_argv(spec, prepare, None, None).await.unwrap();
        let result = execution.result().await.unwrap();
        assert!(result.timed_out);
        assert_eq!((result.exit_code, result.signal), (None, None));
        assert_eq!(result.stdout.text, "");

        let controller = AbortController::new();
        let mut spec = bash.resolve(request("true")).unwrap();
        spec.signal = Some(controller.signal());
        controller.abort(AbortReason::Other("caller".into()));
        let prepare = ArgvSource::Prepare(Box::new(|_signal| Box::pin(async { Ok(vec!["true".to_owned()]) })));
        let Err(Rejection::Aborted(AbortReason::Other(reason))) = bash.execute_argv(spec, prepare, None, None).await else {
            panic!("expected the caller's abort reason")
        };
        assert_eq!(reason, "caller");
    }
}
