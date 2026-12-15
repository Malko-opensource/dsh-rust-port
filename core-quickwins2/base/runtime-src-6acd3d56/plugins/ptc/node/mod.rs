//! `@deepseek-ai/dsh-ptc-runtime-node` (packages/ptc-runtime/ptc-runtime-node):
//! Node execution under file policy with optional owner-scoped retained
//! memory (`index.ts` `NodePtcRuntime`, `execution.ts` `NodeExecution`).
//!
//! Model-written programs run in a Node child exactly as the original runs
//! them (E-171): the child executes the original runner unchanged
//! ([`carrier::PROCESS_BUNDLE`]); this host owns process lifecycle, the
//! binding RPC, limits, cancellation, lossless JSON results, captured output
//! and structured failures.
pub mod carrier;
pub mod config;
pub mod policy;
pub mod process;
pub mod rpc;
pub mod wire;
pub mod worker;

use super::seam::{
    InitializerDisposer, PtcProgramFormat, PtcRunRequest, PtcRunResult, PtcRunSpec, PtcRuntime, PtcRuntimeError,
    PtcRuntimeErrorCode, PtcRuntimeHandle, StateOwner,
};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::SessionEvent;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::permissions::sandbox::{ConfinedArgv, SandboxError, SandboxExecutionPolicy, SandboxHandle, SandboxMode};
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use crate::plugins::shell::signal::{AbortController, AbortReason, AbortSignal};
use config::{clamp_timeout, resolve_mode, Mode, NodeConfig};
use policy::{Latch, PolicyProcesses};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use worker::ProgramWorker;

/// The provider's view of its host services (`fs`, `sandbox`,
/// `sandboxPolicy`, `sessions`, `logger`), so tests can stand in for them.
pub trait PtcHost: Send + Sync {
    /// `ctx.sandboxPolicy.resolve()` with no Session.
    fn default_policy(&self) -> Result<SandboxExecutionPolicy, String>;
    /// `ctx.sandboxPolicy.defaultMode`.
    fn default_mode(&self) -> Option<SandboxMode>;
    /// `ctx.sandbox.confine(argv, policy, signal)`.
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxExecutionPolicy,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>>;
    /// The live Session's resolved mode (`sandboxPolicy.resolve({ session }).mode`).
    fn session_mode(&self, session_id: &str) -> Option<SandboxMode>;
    /// `ctx.logger.warn`.
    fn warn(&self, message: String);
}

struct ContextHost {
    ctx: Context,
}

impl PtcHost for ContextHost {
    fn default_policy(&self) -> Result<SandboxExecutionPolicy, String> {
        let service = self.ctx.get::<SandboxPolicyService>("sandboxPolicy").ok_or("the sandboxPolicy service is unavailable")?;
        service.resolve(None, None).map_err(|error| error.message)
    }
    fn default_mode(&self) -> Option<SandboxMode> {
        self.ctx.get::<SandboxPolicyService>("sandboxPolicy").map(|service| service.default_mode)
    }
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxExecutionPolicy,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>> {
        match self.ctx.get::<SandboxHandle>("sandbox") {
            Some(sandbox) => sandbox.confine(argv, policy, signal),
            None => Box::pin(async {
                Err(SandboxError::unavailable(SandboxMode::ReadOnly, Some("the sandbox service is unavailable")))
            }),
        }
    }
    fn session_mode(&self, session_id: &str) -> Option<SandboxMode> {
        let agents = self.ctx.get::<crate::plugins::agent_loop::Agents>("agents")?;
        let agent: AgentRef = agents.get(session_id)?;
        let service = self.ctx.get::<SandboxPolicyService>("sandboxPolicy")?;
        service.resolve(Some(&agent), None).ok().map(|policy| policy.mode)
    }
    fn warn(&self, message: String) {
        self.ctx.warn(message);
    }
}

/// Temporary processes and optional owner reuse share one process implementation.
struct NodeExecution {
    host: Arc<dyn PtcHost>,
    config: Arc<NodeConfig>,
    processes: Arc<PolicyProcesses>,
    mode: Arc<Mode>,
    owners: Mutex<HashMap<StateOwner, Arc<ProgramWorker>>>,
    workers: Mutex<Vec<Arc<ProgramWorker>>>,
}

impl NodeExecution {
    fn source(&self) -> &'static str {
        if self.mode.retains_state { "persistent PTC" } else { "ptc-runtime-node" }
    }

    async fn dispose(&self) -> Result<(), String> {
        let workers = self.workers.lock().unwrap().clone();
        let mut first = Ok(());
        for worker in workers {
            match worker.dispose().await {
                Ok(()) => self.workers.lock().unwrap().retain(|other| !Arc::ptr_eq(other, &worker)),
                Err(error) => {
                    if first.is_ok() {
                        first = Err(error);
                    }
                }
            }
        }
        first
    }

    fn resolve(&self, request: PtcRunRequest) -> Result<PtcRunSpec, PtcRuntimeError> {
        let policy = match request.sandbox_policy.clone() {
            Some(policy) => policy,
            None => self.host.default_policy().map_err(PtcRuntimeError::plain)?,
        };
        let cwd = request.cwd.clone().unwrap_or_else(|| policy.workspace_root.clone());
        if !std::path::Path::new(&cwd).is_absolute() {
            return Err(PtcRuntimeError::new(format!("{}: cwd must be absolute", self.source()), PtcRuntimeErrorCode::InvalidArgument));
        }
        let label = if self.mode.retains_state { "persistent PTC timeoutMs" } else { "ptc-runtime-node: timeoutMs" };
        let timeout_ms = match request.timeout_ms {
            Some(None) => None,
            requested => Some(
                clamp_timeout(requested.flatten(), self.config.timeout_ms, self.config.max_timeout_ms, label)
                    .map_err(PtcRuntimeError::plain)?,
            ),
        };
        Ok(PtcRunSpec {
            program: request.program,
            discard_completion: request.discard_completion,
            state_owner: request.state_owner,
            bindings: request.bindings,
            cwd,
            timeout_ms,
            sandbox_policy: Some(policy),
            signal: request.signal,
        })
    }

    async fn run(&self, spec: PtcRunSpec, initialization: Option<String>) -> Result<PtcRunResult, PtcRuntimeError> {
        let Some(policy) = spec.sandbox_policy.clone() else {
            return Err(PtcRuntimeError::new("ptc-runtime-node: run requires a resolved sandbox policy", PtcRuntimeErrorCode::InvalidArgument));
        };
        let bad_timeout = spec.timeout_ms.is_some_and(|ms| !ms.is_finite() || ms <= 0.0 || ms > self.config.max_timeout_ms);
        if !std::path::Path::new(&spec.cwd).is_absolute() || bad_timeout {
            return Err(PtcRuntimeError::new("ptc-runtime-node: run requires resolved cwd and timeout", PtcRuntimeErrorCode::InvalidArgument));
        }
        let bindings = worker::validate_bindings(&spec.bindings, self.mode.format)?;
        let owner = if self.mode.retains_state { spec.state_owner.clone() } else { None };
        let mut existing = owner.as_ref().and_then(|owner| self.owners.lock().unwrap().get(owner).cloned());
        if let Some(worker) = &existing {
            worker.assert_idle()?;
            if !worker.closed()
                && (worker.policy.mode != policy.mode
                    || worker.policy.workspace_root != policy.workspace_root
                    || worker.policy.session_id != policy.session_id)
            {
                return Err(PtcRuntimeError::new(
                    "persistent PTC: release the retained environment before changing its sandbox policy",
                    PtcRuntimeErrorCode::Conflict,
                ));
            }
        }
        if existing.as_ref().is_none_or(|worker| worker.closed()) {
            if let Some(stale) = existing.take() {
                self.workers.lock().unwrap().retain(|other| !Arc::ptr_eq(other, &stale));
            }
            let worker = ProgramWorker::new(
                self.host.clone(),
                self.config.clone(),
                policy,
                self.processes.clone(),
                self.mode.clone(),
                owner.is_some(),
                initialization,
            );
            self.workers.lock().unwrap().push(worker.clone());
            if let Some(owner) = &owner {
                self.owners.lock().unwrap().insert(owner.clone(), worker.clone());
            }
            existing = Some(worker);
        }
        let worker = existing.expect("worker");
        let result = worker.run(spec, bindings).await;
        if worker.cleanup_complete() {
            self.workers.lock().unwrap().retain(|other| !Arc::ptr_eq(other, &worker));
        }
        Ok(result)
    }

    async fn release(&self, owner: &StateOwner) -> Result<(), String> {
        let Some(worker) = self.owners.lock().unwrap().get(owner).cloned() else { return Ok(()) };
        worker.dispose().await?;
        let mut owners = self.owners.lock().unwrap();
        if owners.get(owner).is_some_and(|current| Arc::ptr_eq(current, &worker)) {
            owners.remove(owner);
        }
        drop(owners);
        self.workers.lock().unwrap().retain(|other| !Arc::ptr_eq(other, &worker));
        Ok(())
    }
}

struct LiveRun {
    id: u64,
    controller: AbortController,
    finished: Latch<()>,
}

struct InitializerRegistration {
    id: u64,
    program: String,
    removing: bool,
    cleanup: Option<Latch<Result<(), String>>>,
}

struct Inner {
    host: Arc<dyn PtcHost>,
    config: Arc<NodeConfig>,
    execution: NodeExecution,
    processes: Arc<PolicyProcesses>,
    live: Mutex<(u64, Vec<LiveRun>)>,
    disposed: AtomicBool,
    admitted: AtomicBool,
    initializer: Mutex<Option<InitializerRegistration>>,
}

/// Node execution under file policy (`NodePtcRuntime`).
#[derive(Clone)]
pub struct NodePtcRuntime {
    inner: Arc<Inner>,
}

impl NodePtcRuntime {
    /// Construct from a validated config (`new NodePtcRuntime(ctx, config)`).
    pub fn new(host: Arc<dyn PtcHost>, config: NodeConfig) -> Self {
        let config = Arc::new(config);
        let processes = Arc::new(PolicyProcesses::default());
        let mode = Arc::new(resolve_mode(&config));
        let execution = NodeExecution {
            host: host.clone(),
            config: config.clone(),
            processes: processes.clone(),
            mode,
            owners: Mutex::default(),
            workers: Mutex::default(),
        };
        Self {
            inner: Arc::new(Inner {
                host,
                config,
                execution,
                processes,
                live: Mutex::new((0, Vec::new())),
                disposed: AtomicBool::new(false),
                admitted: AtomicBool::new(false),
                initializer: Mutex::new(None),
            }),
        }
    }

    pub fn processes(&self) -> Arc<PolicyProcesses> {
        self.inner.processes.clone()
    }

    async fn drain(inner: &Arc<Inner>, reason: &str) -> Result<(), String> {
        let active: Vec<(AbortController, Latch<()>)> = inner
            .live
            .lock()
            .unwrap()
            .1
            .iter()
            .map(|run| (run.controller.clone(), run.finished.clone()))
            .collect();
        for (controller, _) in &active {
            controller.abort(AbortReason::Other(reason.to_owned()));
        }
        let disposed = inner.execution.dispose().await;
        for (_, finished) in active {
            finished.wait().await;
        }
        disposed
    }

    /// Provider disposal (`ctx.effect` cleanup).
    pub async fn dispose(&self) -> Result<(), String> {
        self.inner.disposed.store(true, Ordering::SeqCst);
        Self::drain(&self.inner, "runtime disposed").await?;
        self.inner.processes.settle_all().await
    }

    fn unavailable(&self, what: &str) -> PtcRuntimeError {
        let source = if self.inner.execution.mode.retains_state { "persistent PTC" } else { "ptc-runtime-node" };
        PtcRuntimeError::new(format!("{source}: {what} after disposal"), PtcRuntimeErrorCode::Unavailable)
    }
}

impl PtcRuntime for NodePtcRuntime {
    fn language(&self) -> &str {
        "typescript"
    }
    fn isolation(&self) -> &str {
        "process"
    }
    fn program_format(&self) -> PtcProgramFormat {
        self.inner.execution.mode.format
    }
    fn retains_state(&self) -> bool {
        self.inner.execution.mode.retains_state
    }
    fn execution_instructions(&self) -> String {
        self.inner.execution.mode.execution_instructions.clone()
    }
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        self.inner.host.default_mode()
    }
    fn timeout(&self) -> Option<(f64, f64)> {
        let config = &self.inner.config;
        Some((config.timeout_ms.min(config.max_timeout_ms), config.max_timeout_ms))
    }

    fn release(&self, owner: &StateOwner) -> BoxFuture<'static, Result<(), String>> {
        let inner = self.inner.clone();
        let owner = owner.clone();
        Box::pin(async move { inner.execution.release(&owner).await })
    }

    /// Known difference: the program is type-stripped on first use rather
    /// than at registration, so a parse error surfaces in the first run.
    fn register_environment_initializer(&self, program: &str) -> Result<InitializerDisposer, String> {
        let inner = &self.inner;
        if inner.disposed.load(Ordering::SeqCst) {
            return Err("ptc-runtime-node: initialization registration after disposal".into());
        }
        if inner.config.execution_mode != config::ExecutionMode::PersistentInMemory {
            return Err("ptc-runtime-node: initialization requires persistent-in-memory execution".into());
        }
        let mut slot = inner.initializer.lock().unwrap();
        if slot.is_some() {
            return Err("ptc-runtime-node: environment initializer is already registered".into());
        }
        if inner.admitted.load(Ordering::SeqCst) {
            return Err("ptc-runtime-node: register initialization before the first run".into());
        }
        let id = crate::plugins::now_ms() as u64 ^ (program.len() as u64).rotate_left(32);
        *slot = Some(InitializerRegistration { id, program: program.to_owned(), removing: false, cleanup: None });
        drop(slot);
        let inner = inner.clone();
        Ok(Arc::new(move || {
            let inner = inner.clone();
            let latch = {
                let mut slot = inner.initializer.lock().unwrap();
                let Some(registration) = slot.as_mut().filter(|registration| registration.id == id) else {
                    return Box::pin(async { Ok(()) }) as BoxFuture<'static, Result<(), String>>;
                };
                registration.removing = true;
                if let Some(cleanup) = &registration.cleanup {
                    let cleanup = cleanup.clone();
                    return Box::pin(async move { cleanup.wait().await });
                }
                let latch = Latch::new();
                registration.cleanup = Some(latch.clone());
                latch
            };
            let settle = latch.clone();
            let work = inner.clone();
            tokio::spawn(async move {
                let result = NodePtcRuntime::drain(&work, "environment initializer removed").await;
                {
                    let mut slot = work.initializer.lock().unwrap();
                    match &result {
                        Ok(()) => *slot = None,
                        Err(_) => {
                            if let Some(registration) = slot.as_mut() {
                                registration.cleanup = None;
                            }
                        }
                    }
                }
                settle.set(result);
            });
            Box::pin(async move { latch.wait().await })
        }))
    }

    fn resolve(&self, request: PtcRunRequest) -> Result<PtcRunSpec, PtcRuntimeError> {
        if self.inner.disposed.load(Ordering::SeqCst) {
            return Err(self.unavailable("resolve"));
        }
        self.inner.execution.resolve(request)
    }

    fn run(&self, spec: PtcRunSpec) -> BoxFuture<'static, Result<PtcRunResult, PtcRuntimeError>> {
        let this = self.clone();
        Box::pin(async move {
            let inner = &this.inner;
            if inner.disposed.load(Ordering::SeqCst) {
                return Err(PtcRuntimeError::new("ptc-runtime-node: run after disposal", PtcRuntimeErrorCode::Unavailable));
            }
            let initialization = {
                let slot = inner.initializer.lock().unwrap();
                if slot.as_ref().is_some_and(|registration| registration.removing) {
                    return Err(PtcRuntimeError::new(
                        "ptc-runtime-node: environment initialization cleanup is incomplete",
                        PtcRuntimeErrorCode::Unavailable,
                    ));
                }
                slot.as_ref().map(|registration| registration.program.clone())
            };
            inner.admitted.store(true, Ordering::SeqCst);
            let initialization = match initialization {
                None => None,
                Some(program) => match carrier::strip_types(program).await {
                    Ok(Ok(code)) => Some(code),
                    Ok(Err(message)) | Err(message) => return Err(PtcRuntimeError::plain(message)),
                },
            };
            let controller = AbortController::new();
            let finished = Latch::new();
            let registration = spec.sandbox_policy.as_ref().and_then(|policy| {
                let current = policy.session_id.as_deref().and_then(|id| inner.host.session_mode(id));
                let controller = controller.clone();
                let finished = finished.clone();
                inner.processes.register(
                    policy,
                    current,
                    Arc::new(move || {
                        controller.abort(AbortReason::Other("sandbox mode changed".into()));
                        let finished = finished.clone();
                        Box::pin(async move {
                            finished.wait().await;
                            Ok(())
                        })
                    }),
                )
            });
            let id = {
                let mut live = inner.live.lock().unwrap();
                live.0 += 1;
                let id = live.0;
                live.1.push(LiveRun { id, controller: controller.clone(), finished: finished.clone() });
                id
            };
            let outcome = async {
                inner
                    .processes
                    .wait(spec.sandbox_policy.as_ref().and_then(|policy| policy.session_id.as_deref()))
                    .await
                    .map_err(PtcRuntimeError::plain)?;
                if inner.disposed.load(Ordering::SeqCst) {
                    return Err(this.unavailable("run"));
                }
                let signal = match &spec.signal {
                    None => controller.signal(),
                    Some(signal) => AbortSignal::any(vec![signal.clone(), controller.signal()]),
                };
                let mut spec = spec;
                spec.signal = Some(signal);
                inner.execution.run(spec, initialization).await
            }
            .await;
            inner.processes.unregister(registration);
            inner.live.lock().unwrap().1.retain(|run| run.id != id);
            finished.set(());
            outcome
        })
    }
}

/// `ptcRuntime`'s expression view.
struct Bridge {
    runtime: NodePtcRuntime,
}

impl ServiceBridge for Bridge {
    fn project(&self) -> Option<Value> {
        let runtime = &self.runtime;
        let (default_ms, max_ms) = runtime.timeout().unwrap_or_default();
        Some(json!({
            "language": runtime.language(),
            "isolation": runtime.isolation(),
            "programFormat": runtime.program_format().as_str(),
            "retainsState": runtime.retains_state(),
            "timeout": {"defaultMs": default_ms, "maxMs": max_ms},
        }))
    }
}

/// The `@deepseek-ai/dsh-ptc-runtime-node` plugin.
pub struct NodePtcRuntimePlugin;

impl Plugin for NodePtcRuntimePlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-ptc-runtime-node"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["fs", "subprocess", "sandbox", "sandboxPolicy"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = NodeConfig::parse(&config)?;
        let host: Arc<dyn PtcHost> = Arc::new(ContextHost { ctx: ctx.clone() });
        let runtime = NodePtcRuntime::new(host, config);
        let processes = runtime.processes();
        let warn_ctx = ctx.clone();
        let warn: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |message| warn_ctx.warn(message));
        ctx.on::<SessionEvent>(Arc::new(move |session: &AgentRef, event: &Value| {
            if event["type"] != "sandbox/mode" {
                return;
            }
            let Some(mode) = event["data"]["mode"].as_str().and_then(SandboxMode::parse) else { return };
            processes.on_mode(&session.id(), mode, warn.clone());
        }))?;
        let handle: PtcRuntimeHandle = Arc::new(runtime.clone());
        ctx.provide("ptcRuntime", Arc::new(handle), Some(Arc::new(Bridge { runtime: runtime.clone() })))?;
        let disposer = runtime.clone();
        let warn_ctx = ctx.clone();
        ctx.effect_async(move || {
            Box::pin(async move {
                if let Err(error) = disposer.dispose().await {
                    warn_ctx.warn(format!("Node ptc-runtime cleanup failed: {error}"));
                }
            })
        })?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
