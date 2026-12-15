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
/// of `scopeOf(ctx)` with its enclosing chain (`scopeChainOf`). A context
/// mounted for a receiver files its controllers and `{ owners: 'scope' }`
/// subscriptions into that receiver's scope, and an owner is dispatched under
/// its agent's receiver; an unscoped context is the global layer and serves
/// every owner.
///
/// Enclosing scopes follow fiber ancestry (`Context::scope_chain`). The host
/// sets receivers only on agent scopes, so a receiver that names no agent is
/// a preset mount (the original's `createScope(owner, key)` of a preset
/// generation): an agent created under it (`create_with(owner)` inside that
/// mount) gets that preset's scope as its parent (`bindScopeParent`), so the
/// preset's controllers serve it and its subscriptions observe it. Another
/// agent is never a scope parent: the original links an agent's scope only to
/// its preset, not to the agent that owns it.
pub struct ReceiverScopes {
    ctx: Option<Context>,
    state: Mutex<ScopeState>,
}

#[derive(Default)]
struct ScopeState {
    /// Receiver → its minted scope.
    minted: HashMap<String, Minted>,
    /// Fiber id of each preset mount seen → its receiver.
    presets: HashMap<u64, String>,
}

struct Minted {
    scope: Scope,
    /// Bumped on every re-mint of this receiver, so children see a new parent.
    generation: u64,
    /// The agent scope fiber it was minted for, when the receiver is a live agent.
    boundary: Option<u64>,
    /// The enclosing preset's receiver and generation.
    parent: Option<(String, u64)>,
}

impl Default for ReceiverScopes {
    fn default() -> Self {
        Self::new(None)
    }
}

impl ReceiverScopes {
    /// Scopes resolved against `ctx`'s `agents` service (none: every
    /// receiver is its own root scope).
    pub fn new(ctx: Option<Context>) -> Self {
        Self {
            ctx,
            state: Mutex::default(),
        }
    }

    pub fn of(&self, ctx: &Context) -> Option<Scope> {
        let receiver = ctx.receiver()?.to_owned();
        let agent = self
            .ctx
            .as_ref()
            .and_then(|own| own.get::<Agents>("agents"))
            .and_then(|agents| agents.get(&receiver));
        // An agent's scope hangs where the agent's own scope fiber does,
        // whichever of its contexts asks.
        let (boundary, chain) = match &agent {
            Some(agent) => {
                let scope = AgentHandle::context(agent.as_ref());
                (Some(scope.fiber().id), scope.scope_chain())
            }
            None => {
                self.state.lock().unwrap().presets.insert(ctx.fiber().id, receiver.clone());
                (None, ctx.scope_chain())
            }
        };
        Some(self.mint(&receiver, boundary, &chain).0)
    }

    /// The scope of `receiver` whose own fiber chain is `chain` (nearest
    /// first), with its generation.
    fn mint(&self, receiver: &str, boundary: Option<u64>, chain: &[u64]) -> (Scope, u64) {
        let enclosing = {
            let state = self.state.lock().unwrap();
            chain.iter().enumerate().find_map(|(index, id)| {
                state
                    .presets
                    .get(id)
                    .filter(|preset| preset.as_str() != receiver)
                    .map(|preset| (index, preset.clone()))
            })
        };
        let parent = enclosing.map(|(index, preset)| {
            let (scope, generation) = self.mint(&preset, None, &chain[index + 1..]);
            (scope, (preset, generation))
        });
        let parent_key = parent.as_ref().map(|(_, key)| key.clone());
        let mut state = self.state.lock().unwrap();
        let mut generation = 0;
        if let Some(known) = state.minted.get_mut(receiver) {
            let same_instance = match (known.boundary, boundary) {
                (Some(known), Some(boundary)) => known == boundary,
                _ => true,
            };
            if known.parent == parent_key && same_instance {
                known.boundary = known.boundary.or(boundary);
                return (known.scope.clone(), known.generation);
            }
            generation = known.generation + 1;
        }
        let scope = Scope::new(parent.map(|(scope, _)| scope));
        state.minted.insert(
            receiver.to_owned(),
            Minted {
                scope: scope.clone(),
                generation,
                boundary,
                parent: parent_key,
            },
        );
        (scope, generation)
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
            self.scopes.of(&scope_ctx),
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
                    // `waitAborted()`: an `Error` named `AbortError`, no identity.
                    ToolError::cancellation(error.message)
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
        self.registry.attach_controller(self.scopes.of(ctx))
    }

    /// `events.subscribe({ owners: 'scope' })` from `ctx`: the events of the
    /// owners its scope covers, every owner's from an unscoped context.
    pub fn subscribe(
        &self,
        ctx: &Context,
        listener: impl Fn(&JobEvent) + Send + Sync + 'static,
    ) -> Option<Subscription> {
        self.registry.subscribe(EventFilter::Scope(self.scopes.of(ctx)), listener)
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
        let scopes = Arc::new(ReceiverScopes::new(Some(ctx.clone())));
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
