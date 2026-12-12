//! Port of `@deepseek-ai/dsh-terminal-bash` (packages/terminal/terminal-bash): the persistent bash / pwsh backend of
//! the `terminals` service. A session is one shell behind a PTY with the controlled prompt `dsh> ` (OSC 133;D marks
//! each prompt) and readiness detection; see `session.rs`.
//!
//! The Cordis edges are reached through [`BashExecution`] (`sandboxPolicy.resolve`, `ctx.get('sandbox')`,
//! `workingDirectory.ensure`). The sandbox-mode fence (`ensureSandboxModeFence`, an `internal/dispatch` listener that
//! vetoes a `sandbox/mode` session event while the owner has terminals) is [`sandbox_mode_fence`], for the host's
//! session-event veto to call.
pub mod sanitize;
pub mod session;

use super::{Backend, BackendSession, BackendSpawnSpec, SendRequest, TerminalError, TerminalSessionService, WaitReason};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use crate::plugins::subprocess_terminal::{SubprocessTerminals, TerminalSpawnSpec};
use crate::plugins::terminal_controller::controller::{SandboxPolicy, TerminalSandbox};
use crate::plugins::terminal_controller::terminal::abort_wait;
use crate::plugins::terminal_controller::types::TerminalSandboxMode;
use serde_json::Value;
use session::LocalPtySession;
use std::sync::Arc;

pub const NAME: &str = "terminal-bash";
pub const INJECT: [&str; 4] = ["terminals", "sandboxPolicy", "subprocess", "workingDirectory"];

/// `ENCODING_PREAMBLE` of @deepseek-ai/dsh-pwsh-local.
/// DEDUP at integration: copy of `plugins::shell::pwsh_local::ENCODING_PREAMBLE` (not mounted yet).
pub const ENCODING_PREAMBLE: &str = "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); $OutputEncoding = [System.Text.UTF8Encoding]::new($false); ";

/// `PWSH_PROMPT_SETUP`.
pub fn pwsh_prompt_setup() -> String {
    format!(
        "function prompt {{ [Console]::Write([char]27 + ']133;D;' + [int]$LASTEXITCODE + [char]7); '{}' }}",
        sanitize::CONTROLLED_PROMPT
    )
}

pub const DEFAULT_BASH_SHELL: &str = "/bin/bash";
pub const DEFAULT_BASH_ARGS: [&str; 3] = ["--noprofile", "--norc", "-i"];
pub const DEFAULT_PWSH_ARGS: [&str; 2] = ["-NoLogo", "-NoProfile"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellDialect {
    Bash,
    Pwsh,
}

/// `ResolvedConfig` (Schemastery defaults applied, shell path and arguments resolved).
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedConfig {
    pub backend_type: String,
    pub shell_dialect: ShellDialect,
    pub shell_path: String,
    pub shell_args: Vec<String>,
    pub rows: f64,
    pub cols: f64,
    pub scrollback_lines: f64,
    pub scrollback_max_bytes: f64,
    pub max_read_bytes: f64,
    pub poll_interval_ms: f64,
    pub exact_probe_after_ms: f64,
    pub idle_silence_ms: f64,
    pub handoff_grace_ms: f64,
    pub prompt_tail_grace_ms: f64,
    pub timeout_ms: f64,
    pub dispose_grace_ms: f64,
}

/// `resolveConfig(Config(value))` then `validateConfig`. `resolvePwshPath` gives `pwsh` (the Windows install-path
/// search of pwsh-local is not repeated here).
pub fn resolve_config(value: &Value) -> Result<ResolvedConfig, String> {
    let object = value.as_object().cloned().unwrap_or_default();
    let number = |key: &str, default: f64| -> Result<f64, String> {
        match object.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(value) => value.as_f64().ok_or_else(|| format!("expected number but got {value}")),
        }
    };
    let string = |key: &str| -> Result<Option<String>, String> {
        match object.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(value) => Err(format!("expected string but got {value}")),
        }
    };
    let dialect = match string("shellDialect")?.as_deref() {
        None | Some("bash") => ShellDialect::Bash,
        Some("pwsh") => ShellDialect::Pwsh,
        Some(other) => return Err(format!("expected \"bash\" | \"pwsh\" but got \"{other}\"")),
    };
    let shell_args: Option<Vec<String>> = match object.get("shellArgs") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => Some(
            items
                .iter()
                .map(|item| item.as_str().map(str::to_string).ok_or_else(|| format!("expected string but got {item}")))
                .collect::<Result<_, _>>()?,
        ),
        Some(value) => return Err(format!("expected array but got {value}")),
    };
    let config = ResolvedConfig {
        backend_type: string("backendType")?.unwrap_or_else(|| "shell".into()),
        shell_dialect: dialect,
        shell_path: match string("shellPath")? {
            Some(path) if !path.is_empty() => path,
            _ if dialect == ShellDialect::Pwsh => "pwsh".into(),
            _ => DEFAULT_BASH_SHELL.into(),
        },
        shell_args: match shell_args {
            Some(args) if !args.is_empty() => args,
            _ if dialect == ShellDialect::Pwsh => DEFAULT_PWSH_ARGS.map(String::from).to_vec(),
            _ => DEFAULT_BASH_ARGS.map(String::from).to_vec(),
        },
        rows: number("rows", 40.0)?,
        cols: number("cols", 160.0)?,
        scrollback_lines: number("scrollbackLines", 10_000.0)?,
        scrollback_max_bytes: number("scrollbackMaxBytes", 4.0 * 1024.0 * 1024.0)?,
        max_read_bytes: number("maxReadBytes", 256.0 * 1024.0)?,
        poll_interval_ms: number("pollIntervalMs", 50.0)?,
        exact_probe_after_ms: number("exactProbeAfterMs", 150.0)?,
        idle_silence_ms: number("idleSilenceMs", 3_000.0)?,
        handoff_grace_ms: number("handoffGraceMs", 500.0)?,
        prompt_tail_grace_ms: number("promptTailGraceMs", 0.0)?,
        timeout_ms: number("timeoutMs", 30_000.0)?,
        dispose_grace_ms: number("disposeGraceMs", 3_000.0)?,
    };
    validate_config(&config)?;
    Ok(config)
}

fn safe_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value && value.abs() <= 9_007_199_254_740_991.0
}

/// `validateConfig`.
pub fn validate_config(config: &ResolvedConfig) -> Result<(), String> {
    if config.backend_type.is_empty() {
        return Err("terminal-bash: backendType must be non-empty".into());
    }
    if config.shell_path.is_empty() {
        return Err("terminal-bash: shellPath must be non-empty".into());
    }
    // Object.entries order of the resolved config.
    let numbers = [
        ("rows", config.rows),
        ("cols", config.cols),
        ("scrollbackLines", config.scrollback_lines),
        ("scrollbackMaxBytes", config.scrollback_max_bytes),
        ("maxReadBytes", config.max_read_bytes),
        ("pollIntervalMs", config.poll_interval_ms),
        ("exactProbeAfterMs", config.exact_probe_after_ms),
        ("idleSilenceMs", config.idle_silence_ms),
        ("handoffGraceMs", config.handoff_grace_ms),
        ("timeoutMs", config.timeout_ms),
        ("disposeGraceMs", config.dispose_grace_ms),
    ];
    for (name, value) in numbers {
        if !safe_integer(value) || value <= 0.0 {
            return Err(format!("terminal-bash: {name} must be a positive safe integer"));
        }
    }
    if !safe_integer(config.prompt_tail_grace_ms) || config.prompt_tail_grace_ms < 0.0 {
        return Err("terminal-bash: promptTailGraceMs must be a non-negative safe integer".into());
    }
    if config.max_read_bytes > config.scrollback_max_bytes {
        return Err("terminal-bash: maxReadBytes must not exceed scrollbackMaxBytes".into());
    }
    if config.handoff_grace_ms < config.poll_interval_ms {
        return Err("terminal-bash: handoffGraceMs must be at least pollIntervalMs so one readiness poll runs inside the grace window".into());
    }
    if config.prompt_tail_grace_ms != 0.0 && config.prompt_tail_grace_ms < config.poll_interval_ms {
        return Err("terminal-bash: promptTailGraceMs must be zero or at least pollIntervalMs so a nonzero tolerance contains one readiness poll".into());
    }
    Ok(())
}

/// The execution-world services the backend reads.
pub trait BashExecution: Send + Sync {
    /// `sandboxPolicy.resolve({ session: owner.session })`.
    fn policy(&self, owner: &AgentRef) -> SandboxPolicy;
    /// `ctx.get('sandbox')`.
    fn sandbox(&self) -> Option<Arc<dyn TerminalSandbox>>;
    /// `workingDirectory.ensure(owner, signal)`.
    fn ensure_working_directory(&self, owner: &AgentRef, signal: Signal) -> BoxFuture<'static, Result<String, String>>;
}

/// `childEnvironment(spec, dialect)`, in the original's key order.
pub fn child_environment(spec: &BackendSpawnSpec, dialect: ShellDialect) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = [
        ("TERM", "dumb".to_string()),
        ("PAGER", "cat".into()),
        ("GIT_PAGER", "cat".into()),
        ("DSH_SHELL", "1".into()),
        ("DSH_SESSION_ID", spec.owner.id()),
        ("DSH_PTY_SESSION_ID", spec.session_id.clone()),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value))
    .collect();
    let prompt = sanitize::CONTROLLED_PROMPT;
    match dialect {
        ShellDialect::Pwsh => env.push(("NO_COLOR".into(), "1".into())),
        ShellDialect::Bash => {
            env.push(("PS1".into(), prompt.into()));
            env.push((
                "PROMPT_COMMAND".into(),
                format!("printf \"\\033]133;D;%s\\007\" \"$?\"; PS1='{prompt}'"),
            ));
            env.push(("BASH_SILENCE_DEPRECATION_WARNING".into(), "1".into()));
        }
    }
    env
}

/// `ensureSandboxModeFence`'s veto: a `sandbox/mode` change to `next` is refused while `owner` has open or pending
/// persistent terminals.
pub fn sandbox_mode_fence(service: &TerminalSessionService, owner: &AgentRef, current: &str, next: &str) -> Result<(), String> {
    if next == current || !service.has_owner_activity(owner) {
        return Ok(());
    }
    Err(format!(
        "cannot change sandbox mode from \"{current}\" to \"{next}\" while persistent terminal sessions are open or being created; wait for creation to settle and close them first"
    ))
}

fn startup_timeout() -> TerminalError {
    TerminalError::coded("PTY shell did not reach readiness before startup timeout", "STARTUP_TIMEOUT")
}

fn abort_error() -> TerminalError {
    TerminalError::named_error("AbortError", "This operation was aborted")
}

/// `BashTerminalBackend`.
pub struct BashTerminalBackend {
    config: ResolvedConfig,
    subprocess: Arc<dyn SubprocessTerminals>,
    execution: Arc<dyn BashExecution>,
}

impl BashTerminalBackend {
    pub fn new(config: ResolvedConfig, subprocess: Arc<dyn SubprocessTerminals>, execution: Arc<dyn BashExecution>) -> Arc<Self> {
        Arc::new(Self {
            config,
            subprocess,
            execution,
        })
    }

    async fn spawn_argv(&self, policy: SandboxPolicy, signal: Signal) -> Result<Vec<String>, TerminalError> {
        let mut argv = vec![self.config.shell_path.clone()];
        argv.extend(self.config.shell_args.iter().cloned());
        if policy.mode == TerminalSandboxMode::DangerFullAccess {
            return Ok(argv);
        }
        let Some(sandbox) = self.execution.sandbox() else {
            return Err(TerminalError::coded(
                format!(
                    "terminal-bash: sandbox mode \"{}\" requires a ctx.sandbox provider in the execution world",
                    policy.mode.as_str()
                ),
                "NO_SANDBOX",
            ));
        };
        sandbox.confine(argv, policy, signal).await.map_err(TerminalError::error)
    }

    async fn spawn_session(&self, spec: BackendSpawnSpec) -> Result<Arc<LocalPtySession>, TerminalError> {
        let aborted = |signal: &Signal| *signal.borrow();
        if aborted(&spec.signal) {
            return Err(abort_error());
        }
        let policy = self.execution.policy(&spec.owner);
        let argv = self.spawn_argv(policy, spec.signal.clone()).await?;
        if aborted(&spec.signal) {
            return Err(abort_error());
        }
        if argv.is_empty() {
            let mut error = TerminalError::named_error("SubprocessError", "terminal-bash: sandbox returned empty argv");
            error.code = Some("SUBPROCESS_INVALID_ARGV".into());
            return Err(error);
        }
        let cwd = match &spec.cwd {
            Some(cwd) => cwd.clone(),
            None => self
                .execution
                .ensure_working_directory(&spec.owner, spec.signal.clone())
                .await
                .map_err(TerminalError::error)?,
        };
        let terminal = self
            .subprocess
            .spawn_terminal(TerminalSpawnSpec {
                argv,
                cwd,
                env: child_environment(&spec, self.config.shell_dialect),
                rows: self.config.rows.min(u16::MAX as f64) as u16,
                cols: self.config.cols.min(u16::MAX as f64) as u16,
                terminal_type: "dumb".into(),
                shell_activity: false,
                grace_ms: self.config.dispose_grace_ms,
                signal: Some(spec.signal.clone()),
            })
            .await
            .map_err(|error| TerminalError::named_error(&error.name, error.message))?;
        let session = LocalPtySession::new(terminal, self.config.clone());
        match self.startup(&session, spec.signal.clone()).await {
            Ok(()) => Ok(session),
            Err(error) => match session.close("PTY startup failed").await {
                Ok(()) => Err(error),
                Err(cleanup) => Err(TerminalError::backend_cleanup(error, cleanup)),
            },
        }
    }

    /// `startupSession`.
    async fn startup(&self, session: &Arc<LocalPtySession>, signal: Signal) -> Result<(), TerminalError> {
        if *signal.borrow() {
            return Err(abort_error());
        }
        let mut abort_signal = signal.clone();
        match self.config.shell_dialect {
            ShellDialect::Bash => tokio::select! {
                result = session.initialize(Some(signal)) => result,
                _ = abort_wait(&mut abort_signal) => Err(abort_error()),
            },
            ShellDialect::Pwsh => {
                let deadline = tokio::time::Duration::from_millis(self.config.timeout_ms as u64);
                let current: std::sync::Mutex<Option<Arc<dyn super::SendOperation>>> = std::sync::Mutex::new(None);
                let start = async {
                    let mut viewport = String::new();
                    loop {
                        let first = viewport.is_empty();
                        let operation = session.start_send(SendRequest {
                            text: if first {
                                format!("{ENCODING_PREAMBLE}{}", pwsh_prompt_setup())
                            } else {
                                String::new()
                            },
                            submit: first,
                            signal: Some(signal.clone()),
                        })?;
                        *current.lock().unwrap() = Some(operation.clone());
                        let result = operation.done().await?;
                        match result.wait_reason {
                            WaitReason::SessionExit => {
                                return Err(TerminalError::coded("PTY shell exited during startup", "STARTUP_EXITED"))
                            }
                            WaitReason::Timeout => return Err(startup_timeout()),
                            _ => {}
                        }
                        viewport = result.viewport;
                        if result.wait_reason == WaitReason::StdinRead {
                            break;
                        }
                    }
                    session.set_motd(viewport);
                    Ok(())
                };
                tokio::select! {
                    result = start => result,
                    _ = abort_wait(&mut abort_signal) => Err(abort_error()),
                    _ = tokio::time::sleep(deadline) => {
                        if let Some(operation) = current.lock().unwrap().take() {
                            operation.cancel();
                        }
                        Err(startup_timeout())
                    }
                }
            }
        }
    }
}

impl Backend for BashTerminalBackend {
    fn r#type(&self) -> String {
        self.config.backend_type.clone()
    }

    fn spawn(&self, spec: BackendSpawnSpec) -> BoxFuture<'static, Result<Arc<dyn BackendSession>, TerminalError>> {
        let backend = Self {
            config: self.config.clone(),
            subprocess: self.subprocess.clone(),
            execution: self.execution.clone(),
        };
        Box::pin(async move {
            backend
                .spawn_session(spec)
                .await
                .map(|session| session as Arc<dyn BackendSession>)
        })
    }
}

#[cfg(test)]
mod tests;
