//! Sandbox-consuming shell executors: the ports of
//! packages/shell/bash-sandbox and packages/shell/pwsh-sandbox (a deliberate
//! call-for-call mirror in the original; one generic executor here).
//!
//! Each wraps the exact local argv through the `sandbox` provider, inherits
//! the local process mechanics, and reports the selected mode, enforcement
//! and denial facts. Positive runner-executable evidence identifies a broken
//! confinement runner: foreground results reject with `SANDBOX_UNAVAILABLE`,
//! while background processes carry `runnerFailed`; other provider
//! rejections keep the local executor's semantics. The tool owns approval
//! and passes a complete per-call policy; direct callers fall back to the
//! deployment policy (`sandboxPolicy.resolve()`).
use super::bash_local::{ArgvSource, BashConfig, LocalBashExecutor, ProcessDone, Started};
use super::pwsh_local::PwshLocalExecutor;
use super::shell::{
    ShellExecRequest, ShellExecSpec, ShellExecution, ShellExecutor, ShellRunResult,
    ShellSandboxInfo, ShellService,
};
use super::subprocess::{ErrorValue, Rejection, SubprocessService};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::{
    classify_runner_failure, is_runner_spawn_failure, matches_signature, ConfinedArgv,
    SandboxEnforcement, SandboxError, SandboxHandle, SpawnFailure,
};
use crate::plugins::permissions::{SandboxExecutionPolicy, SandboxMode, SandboxPolicyService};
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub const BASH_PACKAGE: &str = "@deepseek-ai/dsh-bash-sandbox";
pub const PWSH_PACKAGE: &str = "@deepseek-ai/dsh-pwsh-sandbox";

/// The local executor a sandboxing subclass extends: its lifecycle
/// mechanics and the exact argv its `execute` would run.
pub trait LocalArgv: Clone + Send + Sync + 'static {
    fn local(&self) -> &LocalBashExecutor;
    /// `['bash', '-c', command]` / the pwsh executor's `argv(spec)`.
    fn local_argv(&self, spec: &ShellExecSpec) -> Vec<String>;
}

impl LocalArgv for LocalBashExecutor {
    fn local(&self) -> &LocalBashExecutor {
        self
    }
    fn local_argv(&self, spec: &ShellExecSpec) -> Vec<String> {
        vec!["bash".into(), "-c".into(), spec.command.clone()]
    }
}

impl LocalArgv for PwshLocalExecutor {
    fn local(&self) -> &LocalBashExecutor {
        self.executor()
    }
    fn local_argv(&self, spec: &ShellExecSpec) -> Vec<String> {
        self.argv(spec)
    }
}

/// The permissions classifiers read an `i32` exit; a Windows Job code past
/// `i32::MAX` keeps its bits (still nonzero, never one of the gated codes).
fn signed(code: Option<i64>) -> Option<i32> {
    code.map(|code| code as i32)
}

/// `classifyDenial`: a failed run against the active wrap's denial dialect.
pub fn classify_denial(result: &ShellRunResult, signatures: &[String]) -> bool {
    matches_signature(signed(result.exit_code), &result.stderr.text, signatures)
}

fn enforcement_name(enforcement: SandboxEnforcement) -> String {
    match enforcement {
        SandboxEnforcement::Full => "full",
        SandboxEnforcement::Partial => "partial",
    }
    .into()
}

/// A harness error as the thrown value the shell layer carries.
pub fn sandbox_error_value(error: &SandboxError) -> ErrorValue {
    ErrorValue {
        name: error.name.into(),
        message: error.message.clone(),
        code: (!error.code.is_empty()).then(|| error.code.into()),
        ..ErrorValue::default()
    }
}

/// The spawn-rejection facts `isRunnerSpawnFailure` reads (`code`, `syscall`, `path`).
fn spawn_failure_of(rejection: &Rejection) -> Option<SpawnFailure> {
    match rejection {
        Rejection::Error(error) => Some(SpawnFailure {
            code: error.code.clone(),
            syscall: error.syscall.clone(),
            path: error.path.clone(),
        }),
        Rejection::Aborted(_) => None,
    }
}

fn runner_spawn_failure(rejection: &Rejection, runner: Option<&str>, workdir: &str) -> bool {
    spawn_failure_of(rejection).is_some_and(|failure| is_runner_spawn_failure(&failure, runner, workdir))
}

/// `SandboxBashExecutor` / `SandboxPwshExecutor`.
#[derive(Clone)]
pub struct SandboxShellExecutor<L: LocalArgv> {
    local: L,
    sandbox: SandboxHandle,
    policy: Arc<SandboxPolicyService>,
    /// The configured default mode: the capability fact for schema advertisement.
    mode: SandboxMode,
}

impl<L: LocalArgv> SandboxShellExecutor<L> {
    pub fn new(local: L, sandbox: SandboxHandle, policy: Arc<SandboxPolicyService>) -> Self {
        let mode = policy.default_mode;
        Self {
            local,
            sandbox,
            policy,
            mode,
        }
    }

    async fn run(self, spec: ShellExecSpec) -> Result<ShellExecution, Rejection> {
        let policy = spec
            .sandbox_policy
            .clone()
            .expect("resolve() stamps a complete sandbox policy");
        let mode = policy.mode;
        let argv = self.local.local_argv(&spec);
        if mode == SandboxMode::DangerFullAccess {
            let execution = self
                .local
                .local()
                .execute_argv(spec, ArgvSource::Argv(argv), None, None)
                .await?;
            execution.decorate_result(Box::new(move |result| {
                result.map(|result| ShellRunResult {
                    sandbox: Some(ShellSandboxInfo {
                        mode,
                        denied: false,
                        enforcement: None,
                        runner_failed: None,
                    }),
                    ..result
                })
            }));
            return Ok(execution);
        }

        // The wrap of this call; facts live with this call's process alone.
        let confined: Arc<Mutex<Option<ConfinedArgv>>> = Arc::default();
        let facts: Arc<Mutex<Option<ConfinedArgv>>> = Arc::default();
        let prepare = {
            let sandbox = self.sandbox.clone();
            let confined = confined.clone();
            let policy = SandboxExecutionPolicy { mode, ..policy };
            ArgvSource::Prepare(Box::new(move |signal| {
                Box::pin(async move {
                    let prepared = sandbox
                        .confine(argv, policy, Some(signal.to_registry()))
                        .await
                        .map_err(|error| Rejection::Error(sandbox_error_value(&error)))?;
                    if let Some(reason) = signal.reason() {
                        return Err(Rejection::Aborted(reason));
                    }
                    let wrapped = prepared.argv.clone();
                    *confined.lock().unwrap() = Some(prepared);
                    Ok(wrapped)
                })
            }))
        };
        let on_started: Started = {
            let confined = confined.clone();
            let facts = facts.clone();
            Box::new(move |_process: &ShellExecution| {
                *facts.lock().unwrap() = confined.lock().unwrap().clone();
            })
        };
        let workdir = spec.workdir.clone();
        let on_done: ProcessDone = {
            let facts = facts.clone();
            let workdir = workdir.clone();
            Arc::new(move |process: &ShellExecution, stderr: &str, provider_rejected: bool, provider_error: Option<&Rejection>| {
                let Some(facts) = facts.lock().unwrap().take() else {
                    return;
                };
                // A provider rejection exposes no public failure stage: it is the
                // runner's only when the error independently names argv[0].
                let runner_failed = if provider_rejected {
                    provider_error.is_some_and(|error| {
                        runner_spawn_failure(error, facts.argv.first().map(String::as_str), &workdir)
                    })
                } else {
                    classify_runner_failure(signed(process.exit_code()), stderr, &facts.runner_failure_rules).is_some()
                };
                process.set_sandbox(Some(ShellSandboxInfo {
                    mode,
                    denied: !runner_failed
                        && matches_signature(signed(process.exit_code()), stderr, &facts.denial_signatures),
                    enforcement: Some(enforcement_name(facts.enforcement)),
                    runner_failed: runner_failed.then_some(true),
                }));
            })
        };
        let caller = spec.signal.clone();
        let execution = self
            .local
            .local()
            .execute_argv(spec, prepare, Some(on_started), Some(on_done))
            .await?;
        execution.decorate_result(Box::new(move |result| {
            let confined = confined.lock().unwrap().clone();
            match result {
                Ok(result) => {
                    let Some(confined) = confined else {
                        return Ok(ShellRunResult {
                            sandbox: Some(ShellSandboxInfo {
                                mode,
                                denied: false,
                                enforcement: None,
                                runner_failed: None,
                            }),
                            ..result
                        });
                    };
                    // Runner failure outranks denial because the command did not
                    // run; carry the matched fatal line.
                    if let Some(failure) = classify_runner_failure(
                        signed(result.exit_code),
                        &result.stderr.text,
                        &confined.runner_failure_rules,
                    ) {
                        return Err(Rejection::Error(sandbox_error_value(&SandboxError::unavailable(
                            mode,
                            Some(&failure.detail),
                        ))));
                    }
                    let denied = classify_denial(&result, &confined.denial_signatures);
                    Ok(ShellRunResult {
                        sandbox: Some(ShellSandboxInfo {
                            mode,
                            denied,
                            enforcement: Some(enforcement_name(confined.enforcement)),
                            runner_failed: None,
                        }),
                        ..result
                    })
                }
                Err(error) => {
                    // An upstream abort remains cancellation even when it prevents spawn.
                    if let Some(reason) = caller.as_ref().and_then(|signal| signal.reason()) {
                        return Err(Rejection::Aborted(reason));
                    }
                    if let Some(confined) = confined {
                        if runner_spawn_failure(&error, confined.argv.first().map(String::as_str), &workdir) {
                            return Err(Rejection::Error(sandbox_error_value(&SandboxError::unavailable(
                                mode,
                                Some(&error.display()),
                            ))));
                        }
                    }
                    Err(error)
                }
            }
        }));
        Ok(execution)
    }
}

impl<L: LocalArgv> ShellExecutor for SandboxShellExecutor<L> {
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        Some(self.mode)
    }

    /// Stamp a complete per-call policy: the tool's resolved one, else the
    /// deployment policy.
    fn resolve(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
        let mut spec = self.local.local().resolve_request(request)?;
        if spec.sandbox_policy.is_none() {
            spec.sandbox_policy = Some(
                self.policy
                    .resolve(None, None)
                    .map_err(|error| sandbox_error_value(&error))?,
            );
        }
        Ok(spec)
    }

    fn execute(&self, spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>> {
        Box::pin(self.clone().run(spec))
    }
}

fn services(ctx: &Context) -> Result<(Arc<SubprocessService>, SandboxHandle, Arc<SandboxPolicyService>), String> {
    let subprocess = ctx
        .get::<SubprocessService>("subprocess")
        .ok_or("the subprocess service is unavailable")?;
    let sandbox = ctx
        .get::<SandboxHandle>("sandbox")
        .ok_or("the sandbox service is unavailable")?;
    let policy = ctx
        .get::<SandboxPolicyService>("sandboxPolicy")
        .ok_or("the sandboxPolicy service is unavailable")?;
    Ok((subprocess, (*sandbox).clone(), policy))
}

fn provide<L: LocalArgv>(ctx: &Context, executor: SandboxShellExecutor<L>) -> Result<(), String> {
    let service = Arc::new(ShellService(Arc::new(executor)));
    ctx.provide("shell", service.clone(), Some(ShellService::bridge(&service)))?;
    Ok(())
}

/// `@deepseek-ai/dsh-bash-sandbox`: registers as `shell` in place of the
/// local executor; config is the local executor's, verbatim.
struct BashSandboxPlugin;

impl Plugin for BashSandboxPlugin {
    fn name(&self) -> &str {
        BASH_PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subprocess", "sandbox", "sandboxPolicy"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let (subprocess, sandbox, policy) = services(ctx)?;
        let config = BashConfig::from_value(&config, BashConfig::default())?;
        let local = LocalBashExecutor::new(subprocess, config);
        provide(ctx, SandboxShellExecutor::new(local, sandbox, policy))
    }
}

/// `@deepseek-ai/dsh-pwsh-sandbox`: the pwsh twin; config is pwsh-local's.
struct PwshSandboxPlugin;

impl Plugin for PwshSandboxPlugin {
    fn name(&self) -> &str {
        PWSH_PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subprocess", "sandbox", "sandboxPolicy"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let (subprocess, sandbox, policy) = services(ctx)?;
        let local = super::pwsh_local::executor_from_config(subprocess, &config)?;
        provide(ctx, SandboxShellExecutor::new(local, sandbox, policy))
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        BASH_PACKAGE => Some(Arc::new(BashSandboxPlugin)),
        PWSH_PACKAGE => Some(Arc::new(PwshSandboxPlugin)),
        _ => None,
    }
}

#[cfg(all(test, unix))]
#[path = "sandbox_exec_tests.rs"]
mod tests;
