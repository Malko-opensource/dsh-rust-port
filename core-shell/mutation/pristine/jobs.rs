//! `@deepseek-ai/dsh-jobs` (the `jobs` seam) and `@deepseek-ai/dsh-jobs-local`
//! (its process-local registry) over the product's `local_jobs` module.
//!
//! The registry itself — admission, per-owner limits, output rings and
//! pumps, settlement, waits, event fan-out and Session job records — is
//! `crate::local_jobs`. This module binds it to the plugin host: owners
//! resolve to live agents through the `agents` service, each owner's
//! records are appended through the agent so `session/event` listeners
//! observe them, and the service is torn down with its fiber.
use super::tool_support::ToolError;
use crate::job_output_pump::OutputSource;
use crate::local_jobs::{
    AccessError, Controller, EventFilter, Hooks, JobConfig, JobEvent, JobJournalEntry, JobOwners,
    JobRequest, Kill, LiveJobOwner, LocalJobs, Outcome, Producer, Scope, SessionJobJournal, Subscription,
};
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::context::Effect;
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::{Context, ServiceBridge};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::wire::WireText;
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, Weak};

/// UTF-16 wire text of a Rust string.
pub fn wire(text: &str) -> WireText {
    WireText(text.encode_utf16().collect())
}

/// A Rust string of wire text.
pub fn text(wire: &WireText) -> String {
    String::from_utf16_lossy(&wire.0)
}

const JOB_ERROR_CODES: [&str; 6] = [
    "JOB_CONTROLLER_UNAVAILABLE",
    "JOB_NOT_FOUND",
    "JOB_FOREIGN_SESSION",
    "JOB_OWNER_NOT_LIVE",
    "JOB_OWNER_REGISTRY_UNAVAILABLE",
    "JOB_LIMIT_REACHED",
];

/// The thrown value of a registry failure: `JobError` for coded job errors,
/// a plain `Error` (or `AbortError`) otherwise.
pub fn job_error(error: AccessError) -> ToolError {
    if JOB_ERROR_CODES.contains(&error.code) {
        ToolError::harness("JobError", error.code, error.message)
    } else {
        ToolError::plain(error.message)
    }
}

/// Appends an owner's job records through its agent, so they are published.
pub(super) struct AgentJournal(pub(super) Weak<dyn AgentHandle>);

impl SessionJobJournal for AgentJournal {
    fn append(&self, entry: &JobJournalEntry) -> Result<(), String> {
        let agent = self.0.upgrade().ok_or("the owning agent is gone")?;
        let record = serde_json::to_value(entry).map_err(|error| error.to_string())?;
        let kind = record["type"].as_str().unwrap_or_default().to_owned();
        AgentHandle::append(agent.as_ref(), &kind, record["data"].clone(), None, false).map(drop)
    }
}

/// The registry scope of each host event receiver: the plugin host's analog
/// of `scopeOf(ctx)`. A context mounted for a receiver (an agent id) files its
/// controllers and `{ owners: 'scope' }` subscriptions into that receiver's
/// scope, and an owner is dispatched under its agent's receiver; an unscoped
/// context is the global layer and serves every owner. The host has no
/// enclosing (preset) scope chain yet, so each scope has no parent.
#[derive(Default)]
pub struct ReceiverScopes(Mutex<HashMap<String, Scope>>);

impl ReceiverScopes {
    pub fn of(&self, receiver: Option<&str>) -> Option<Scope> {
        let receiver = receiver?;
        let mut scopes = self.0.lock().unwrap();
        Some(scopes.entry(receiver.to_owned()).or_insert_with(|| Scope::new(None)).clone())
    }
}

/// One admitted agent instance: its owner and the awaited cleanup attached
/// to that agent's own scope (`ownerCleanups`).
struct OwnerEntry {
    agent: Weak<Agent>,
    owner: Arc<LiveJobOwner>,
    cleanup: Option<Effect>,
}

/// Owner resolution through the `agents` service, one stable owner per live agent instance.
pub struct AgentOwners {
    me: Weak<AgentOwners>,
    ctx: Context,
    owners: Mutex<Vec<OwnerEntry>>,
    scopes: Arc<ReceiverScopes>,
}

impl JobOwners for AgentOwners {
    fn get(&self, session: &WireText) -> Option<Arc<LiveJobOwner>> {
        let agents = self.ctx.get::<Agents>("agents")?;
        let agent = agents.get(&text(session))?;
        let mut owners = self.owners.lock().unwrap();
        owners.retain(|entry| entry.agent.strong_count() > 0);
        if let Some(entry) = owners
            .iter()
            .find(|entry| std::ptr::eq(entry.agent.as_ptr(), Arc::as_ptr(&agent)))
        {
            return Some(entry.owner.clone());
        }
        let handle: Arc<dyn AgentHandle> = agent.clone();
        // The agent's own receiver-scoped fiber: its scope and its lifetime.
        let scope_ctx = handle.context();
        let journal: Arc<dyn SessionJobJournal> = Arc::new(AgentJournal(Arc::downgrade(&handle)));
        let owner = Arc::new(LiveJobOwner::new(
            session.clone(),
            self.scopes.of(scope_ctx.receiver()),
            Some(journal),
        ));
        // `ensureOwnerCleanup`: the agent's disposal awaits cancelling and
        // dropping its jobs before its Session writer closes. A disposing
        // scope rejects the effect, and then the agent admits no work.
        let cleanup = {
            let me = self.me.clone();
            let owner = owner.clone();
            let agent = Arc::downgrade(&agent);
            scope_ctx
                .effect_async(move || {
                    Box::pin(async move {
                        if let Some(me) = me.upgrade() {
                            me.owners
                                .lock()
                                .unwrap()
                                .retain(|entry| !Weak::ptr_eq(&entry.agent, &agent));
                        }
                        owner.dispose().await;
                    })
                })
                .ok()?
        };
        #[cfg(test)]
        owner_hooks::after_cleanup(&text(session));
        // The host checks activity and appends the effect as two steps, so an
        // unload can drain the scope in between and leave this cleanup
        // unreached. Unloading marks the scope before it drains: a scope still
        // active now runs the effect at its unload; otherwise the cleanup is
        // released here and the agent admits no work.
        if !matches!(
            scope_ctx.fiber().state(),
            crate::plugin_host::FiberState::Active | crate::plugin_host::FiberState::Loading
        ) {
            drop(owners);
            cleanup.dispose();
            return None;
        }
        owners.push(OwnerEntry {
            agent: Arc::downgrade(&agent),
            owner: owner.clone(),
            cleanup: Some(cleanup),
        });
        Some(owner)
    }
}

impl AgentOwners {
    /// Detach every owner cleanup once the registry is quiescent (`disposeAll`).
    fn detach_all(&self) {
        let entries: Vec<OwnerEntry> = std::mem::take(&mut *self.owners.lock().unwrap());
        for entry in entries {
            if let Some(cleanup) = entry.cleanup {
                cleanup.dispose();
            }
        }
    }
}

/// `ctx.jobs` (`JobRegistry`), JSON views as the original's `JobView`/`JobRead`.
pub struct JobsService {
    pub registry: Arc<LocalJobs>,
    /// The agent-instance owners, when this service resolves them itself.
    pub owners: Option<Arc<AgentOwners>>,
    pub scopes: Arc<ReceiverScopes>,
}

fn json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

impl JobsService {
    /// Register one job (`start`); `run` returns the producer hooks.
    pub fn start<F, R>(
        &self,
        request: JobRequest,
        sources: Vec<OutputSource>,
        run: R,
    ) -> Result<String, ToolError>
    where
        F: Future<Output = Result<Outcome, WireText>> + Send + 'static,
        R: FnOnce(Producer) -> Result<Hooks<F>, WireText>,
    {
        self.registry
            .start(request, sources, run)
            .map(|id| text(&id))
            .map_err(job_error)
    }

    pub fn list(&self, caller: Option<&str>) -> Vec<Value> {
        let caller = caller.map(wire);
        self.registry
            .list(caller.as_ref())
            .iter()
            .map(json)
            .collect()
    }

    pub fn get(&self, id: &str, caller: Option<&str>) -> Result<Value, ToolError> {
        let caller = caller.map(wire);
        self.registry
            .get(&wire(id), caller.as_ref())
            .map(|view| json(&view))
            .map_err(job_error)
    }

    /// The model read: output since the model cursor, and a final result once (`read`).
    pub fn read(&self, id: &str, caller: Option<&str>) -> Result<Value, ToolError> {
        let caller = caller.map(wire);
        self.registry
            .read(&wire(id), caller.as_ref())
            .map(|read| json(&read))
            .map_err(job_error)
    }

    pub fn kill(&self, id: &str, caller: Option<&str>, reason: Option<&str>) -> Result<Kill, ToolError> {
        let caller = caller.map(wire);
        self.registry
            .kill(&wire(id), caller.as_ref(), reason.map(wire))
            .map_err(job_error)
    }

    pub async fn wait(
        &self,
        id: &str,
        timeout_ms: f64,
        caller: Option<&str>,
        cancellation: Option<tokio::sync::watch::Receiver<bool>>,
    ) -> Result<Value, ToolError> {
        let caller = caller.map(wire);
        self.registry
            .wait(&wire(id), caller.as_ref(), timeout_ms, cancellation)
            .await
            .map(|view| json(&view))
            .map_err(|error| {
                if error.code == "AbortError" {
                    ToolError::plain(error.message)
                } else {
                    job_error(error)
                }
            })
    }

    pub fn remove(&self, id: &str, caller: Option<&str>) -> Result<(), ToolError> {
        let caller = caller.map(wire);
        self.registry
            .remove(&wire(id), caller.as_ref())
            .map_err(job_error)
    }

    /// Serve the owners `ctx`'s scope covers until the returned controller
    /// drops (`attachController`): every owner from an unscoped context.
    pub fn attach_controller(&self, ctx: &Context) -> Controller {
        self.registry.attach_controller(self.scopes.of(ctx.receiver()))
    }

    /// `events.subscribe({ owners: 'scope' })` from `ctx`: the events of the
    /// owners its scope covers, every owner's from an unscoped context.
    pub fn subscribe(
        &self,
        ctx: &Context,
        listener: impl Fn(&JobEvent) + Send + Sync + 'static,
    ) -> Option<Subscription> {
        self.registry.subscribe(EventFilter::Scope(self.scopes.of(ctx.receiver())), listener)
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct JobsLocal;

impl Plugin for JobsLocal {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-jobs-local"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = JobConfig::from_profile(&config)?;
        let scopes = Arc::new(ReceiverScopes::default());
        let owners = Arc::new_cyclic(|me| AgentOwners {
            me: me.clone(),
            ctx: ctx.clone(),
            owners: Mutex::default(),
            scopes: scopes.clone(),
        });
        let registry = Arc::new(LocalJobs::new(Some(owners.clone() as Arc<dyn JobOwners>), config));
        let service = Arc::new(JobsService {
            registry: registry.clone(),
            owners: Some(owners.clone()),
            scopes,
        });
        ctx.provide("jobs", service.clone(), Some(Arc::new(Opaque)))?;
        // `jobs teardown`: the fiber's disposal awaits cancelling and dropping every record.
        ctx.effect_async(move || {
            Box::pin(async move {
                registry.dispose().await;
                owners.detach_all();
            })
        })?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-jobs-local").then(|| Arc::new(JobsLocal) as Arc<dyn Plugin>)
}

/// Test seam: run a hook inside the first owner registration of a session,
/// right after its cleanup effect was registered on the agent's scope.
#[cfg(test)]
pub(super) mod owner_hooks {
    use std::sync::Mutex;

    type Hook = Box<dyn FnOnce() + Send>;
    static HOOKS: Mutex<Vec<(String, Hook)>> = Mutex::new(Vec::new());

    pub(in crate::plugins::shell) fn on_cleanup_registered(session: &str, hook: Hook) {
        HOOKS.lock().unwrap().push((session.to_owned(), hook));
    }

    pub(super) fn after_cleanup(session: &str) {
        let hook = {
            let mut hooks = HOOKS.lock().unwrap();
            hooks.iter().position(|(known, _)| known == session).map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook();
        }
    }
}
