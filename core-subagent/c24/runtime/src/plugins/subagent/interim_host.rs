//! INTERIM HOST SEAMS for the subagent packages.
//!
//! Every host service or method the original subagent packages use that the
//! Rust spine does not expose yet is reached through ONE seam here, named
//! after the original. Package code (manager, service, providers, tools)
//! only talks to [`SubagentHost`], [`HostAgent`] and [`ChildScope`], so the
//! spine's real APIs replace the bodies of [`SpineHost`] without changes to
//! package code. The approved API list is briefs/subagent-host-apis.md
//! (A–E); the letters below refer to it.
//!
//! - [`HostAgent`] — the original `Agent` as the manager uses it: `session`
//!   (`header`, `seq`, `isOwnSeq`, `snapshotEvents`, `append`), `status`,
//!   `whenIdle`, `followup`, `steer`, `inject`, `cancel({kind},
//!   {keepInbox})`, `inbox` sizes, `runMaintenance`, `options`, `model.
//!   current/select`, `ctx.sessions.flush`, the agent-scoped `ctx.on` for
//!   `agent/error`, `agent/inbox/*` and `session/event`, and the
//!   delegated-policy reads (`permissionPresets.current`,
//!   `sandboxPolicy.overrideOf`, `approval`). (A)
//! - [`ChildScope`] — the child's agent-scoped context inside
//!   `agents.create/resume({ setup })`: `tools.register/guard/restrict`,
//!   `tools/result`, `systemPrompt.section/context` with
//!   `getSectionOrder/getContextOrder`, `workingDirectory.set`,
//!   `agentPresets`. (A, B, C)
//! - [`SubagentHost`] — `ctx.agents.get/list/create/resume`,
//!   `ctx.sessions.get`, `agent/disposed`, `sessionPersistence.stat/open`,
//!   `sessionQuery.observeSession`, `llm.resolveCallConfig/
//!   resolveModelInfo/isModelInCatalog`, `workingDirectory.ensure`,
//!   the scoped lifecycle dispatch and `ctx.logger.warn`. (A, D, E)
//!
//! [`SpineHost`] is the implementation over today's spine: children are
//! created and resumed through `Agents::create_with/resume_with` under the
//! manager's `activationOwner` scope, `setup` runs over the child's
//! agent-scoped context ([`SpineChildScope`]), agents read their options and
//! model through `AgentHandle`, and `stat/read` go to `sessionPersistence`.
//! What the spine still cannot do (`tools.restrict`, `agentPresets`, the
//! `llm` route and catalog reads of spine ask 19) fails with an error
//! naming the missing API; the report lists each as a known difference.
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::types::{AgentOptions, ModelSelection};
use crate::agent_inbox_driver::CancelCause;
use crate::plugin_host::registries::agents::{AgentMeta, AgentSetup, CreateAgentOptions, ResumeAgentOptions};
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use serde_json::Value;
use std::sync::{Arc, Mutex, Weak};

/// A live agent as the subagent packages see it. Identity is the `Arc`.
pub type AgentRc = Arc<dyn HostAgent>;

/// `a === b` for agents: the spine handle's identity when there is one.
pub fn same_agent(a: &AgentRc, b: &AgentRc) -> bool {
    agent_key(a) == agent_key(b)
}

/// The identity key of a live agent (the original's object identity).
pub fn agent_key(agent: &AgentRc) -> usize {
    match agent.handle() {
        Some(handle) => Arc::as_ptr(&handle) as *const () as usize,
        None => Arc::as_ptr(agent) as *const () as usize,
    }
}

/// Why an agent's work is cancelled (`CancellationCause.kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelKind {
    User,
    Parent,
}

/// Agent-scoped events the manager observes on a child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentEvent {
    /// `agent/error`.
    Error,
    /// `agent/inbox/inserted`.
    InboxInserted,
    /// `agent/inbox/claimed`.
    InboxClaimed,
    /// `agent/inbox/discarded`.
    InboxDiscarded,
    /// `session/event` for this agent's Session; the listener gets the event.
    SessionEvent,
    /// `agent/disposed`.
    Disposed,
}

/// An agent-scoped listener; `session/event` passes the event.
pub type AgentListener = Arc<dyn Fn(Option<&Value>) + Send + Sync>;

/// A unit of maintenance work run while the agent is held idle.
pub type MaintenanceTask = Box<dyn FnOnce() -> BoxFuture<'static, Result<(), Failure>> + Send>;

/// The delegated-policy facts of a parent agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PolicyFacts {
    /// `permissionPresets.current(session)`.
    pub permission_preset: Option<String>,
    /// `sandboxPolicy.overrideOf(session)`.
    pub sandbox_override: Option<String>,
    /// Whether the `approval` service is composed.
    pub has_approval: bool,
}

pub trait HostAgent: Send + Sync {
    fn id(&self) -> String;
    /// `session.header`.
    fn header(&self) -> Value;
    /// `session.seq`: the next sequence number.
    fn seq(&self) -> u64;
    /// `session.inheritedEventCount`.
    fn inherited_event_count(&self) -> u64;
    /// `session.isOwnSeq(seq)`.
    fn is_own_seq(&self, seq: u64) -> bool {
        seq >= self.inherited_event_count()
    }
    /// `session.snapshotEvents()`.
    fn snapshot_events(&self) -> Vec<Arc<Value>>;
    /// `session.append(type, data)`.
    fn append(&self, kind: &str, data: Value) -> Result<u64, Failure>;
    /// `agent.status === 'idle'`.
    fn is_idle(&self) -> bool;
    /// `agent.whenIdle()`.
    fn when_idle(&self) -> BoxFuture<'static, ()>;
    fn followup(&self, message: Value) -> Result<(), Failure>;
    fn steer(&self, message: Value) -> Result<(), Failure>;
    fn inject(&self, message: Value) -> Result<(), Failure>;
    /// `agent.cancel({ kind }, { keepInbox })`.
    fn cancel(&self, kind: CancelKind, keep_inbox: bool) -> Result<(), Failure>;
    /// `inbox.nextStep.length + inbox.nextTurn.length`.
    fn inbox_pending(&self) -> Result<usize, Failure>;
    /// `agent.runMaintenance(task)`: refused unless the agent is idle.
    fn run_maintenance(&self, task: MaintenanceTask) -> Result<BoxFuture<'static, Result<(), Failure>>, Failure>;
    /// `agent.options`.
    fn options(&self) -> Result<AgentOptions, Failure>;
    /// `agent.model.current()`.
    fn model_current(&self) -> Result<Option<ModelSelection>, Failure>;
    /// `agent.model.select(selection)`.
    fn model_select(&self, selection: &ModelSelection) -> Result<(), Failure>;
    /// `ctx.sessions.flush(session)`: whether a durability listener ran.
    fn flush(&self) -> BoxFuture<'static, Result<bool, Failure>>;
    /// `agent.ctx.fiber.state === ACTIVE`.
    fn is_active(&self) -> bool;
    /// Agent-scoped `ctx.on` for `event`, withdrawn when the agent disposes.
    /// The returned subscription removes the listener when disposed;
    /// dropping it keeps the listener for the agent's lifetime.
    fn on(&self, event: AgentEvent, listener: AgentListener) -> Result<Subscription, Failure>;
    /// The ids of the messages queued for the next step (`agent.inbox.nextStep`).
    fn next_step_ids(&self) -> Result<Vec<String>, Failure>;
    fn policy_facts(&self) -> Result<PolicyFacts, Failure>;
    /// The spine handle behind this agent, when it has one.
    fn handle(&self) -> Option<AgentRef> {
        None
    }
    /// `agent.options.subagentDepth`.
    fn runtime_subagent_depth(&self) -> Result<Option<u64>, Failure> {
        Ok(self.options()?.subagent_depth)
    }
}

/// A registered listener; [`Subscription::dispose`] removes it.
pub struct Subscription(Option<Box<dyn FnOnce() + Send + Sync>>);

impl Subscription {
    pub fn new(remove: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self(Some(Box::new(remove)))
    }
    /// A subscription with nothing to remove.
    pub fn none() -> Self {
        Self(None)
    }
    pub fn dispose(mut self) {
        if let Some(remove) = self.0.take() {
            remove()
        }
    }
}

/// The listeners of the manager's owner scope.
pub struct OwnerListeners {
    /// Global `session/event`: every agent's events.
    pub on_event: Arc<dyn Fn(&AgentRc, &Value) + Send + Sync>,
    /// `agent/disposed` for every agent.
    pub on_disposed: Arc<dyn Fn(&AgentRc) + Send + Sync>,
    /// The resident activation's ancestors of an agent, when it is the
    /// resident child (`residentAncestors` of archive admission).
    pub resident_ancestors: Arc<dyn Fn(&AgentRc) -> Option<Vec<String>> + Send + Sync>,
}

/// Disposes an owner scope (`scope.dispose`).
pub type OwnerScope = Box<dyn FnOnce() + Send + Sync>;

/// One tool execution as tool hooks see it (`ToolExecution`).
#[derive(Clone)]
pub struct ToolExec {
    /// `exec.token`.
    pub token: u64,
    /// `exec.parent`: the token of the enclosing execution, if nested.
    pub parent: Option<u64>,
    pub name: String,
    /// `exec.concludeTurn()`.
    pub conclude_turn: Arc<dyn Fn() + Send + Sync>,
}

/// A tool an agent-scoped context registers.
#[derive(Clone)]
pub struct ScopedTool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    /// The structured output's JSON schema.
    pub output_schema: Value,
    /// The model-visible rendering of a successful result.
    pub render: Vec<Value>,
    pub execute: Arc<dyn Fn(Value, &ToolExec) -> Result<Value, Failure> + Send + Sync>,
}

/// `ToolRestriction` (allow/deny lists).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolRestriction {
    pub allow: Option<Vec<String>>,
    pub deny: Option<Vec<String>>,
}

/// The child's agent-scoped context during `setup`.
pub trait ChildScope: Send + Sync {
    fn register_tool(&self, tool: ScopedTool) -> Result<(), Failure>;
    /// `tools.guard(fn)`: a refusal text blocks the execution.
    fn guard(&self, guard: Arc<dyn Fn(&ToolExec) -> Option<String> + Send + Sync>) -> Result<(), Failure>;
    /// `ctx.on('tools/result', fn)` with the result's `isError`.
    fn on_tool_result(&self, listener: Arc<dyn Fn(&ToolExec, bool) + Send + Sync>) -> Result<(), Failure>;
    fn restrict(&self, restriction: ToolRestriction) -> Result<(), Failure>;
    /// `systemPrompt.section({ name, order: getSectionOrder(order), text })`.
    fn section(&self, name: &str, order: &str, text: &str) -> Result<(), Failure>;
    /// `systemPrompt.context({ name, order: getContextOrder(order), text })`.
    fn context(&self, name: &str, order: &str, text: &str) -> Result<(), Failure>;
    /// Whether `workingDirectory` is visible to the child.
    fn has_working_directory(&self) -> bool;
    /// `workingDirectory.set(child, cwd, signal)`.
    fn set_working_directory(&self, cwd: &str, signal: Signal) -> BoxFuture<'static, Result<(), Failure>>;
    /// Whether `agentPresets` is composed.
    fn has_agent_presets(&self) -> bool;
    /// `agentPresets.mount(childCtx, preset)`.
    fn mount_preset(&self, preset: &str) -> BoxFuture<'static, Result<(), Failure>>;
    /// `agentPresets?.composeFrom(childCtx, parent.ctx)`.
    fn compose_from(&self, parent: &AgentRc) -> Result<(), Failure>;
}

/// `setup(childCtx, child)` of `agents.create/resume`.
pub type ChildSetup =
    Box<dyn FnOnce(Arc<dyn ChildScope>, AgentRc) -> BoxFuture<'static, Result<(), Failure>> + Send>;

/// `CreateAgentOptions` as the manager passes them.
pub struct CreateChild {
    pub session_id: String,
    /// `meta`: the child header facts (`childSessionMeta`).
    pub meta: Value,
    pub seed: Option<Vec<Arc<Value>>>,
    /// `parentSource: { sessionId, endSeq }`.
    pub parent_source: Option<(String, u64)>,
    pub inherited_event_count: u64,
    pub agent_options: AgentOptions,
    pub signal: Signal,
    pub setup: ChildSetup,
}

/// `agents.resume({ resumeSessionId, agentOptions, signal, setup })`.
pub struct ResumeChild {
    pub session_id: String,
    pub agent_options: AgentOptions,
    pub signal: Signal,
    pub setup: ChildSetup,
}

/// An `AgentHandle`: the agent and its owner-side disposal.
#[derive(Clone)]
pub struct OwnedChild {
    pub agent: AgentRc,
    pub dispose: Arc<dyn Fn() -> BoxFuture<'static, Result<(), Failure>> + Send + Sync>,
}

/// `SessionObservation` of `sessionQuery.observeSession`.
#[derive(Clone, Debug)]
pub struct Observation {
    pub header: Value,
    pub events: Vec<Arc<Value>>,
    pub inherited_event_count: u64,
    /// `projections.values`; `None` without a projection registry.
    pub projections: Option<serde_json::Map<String, Value>>,
}

/// A failure of `sessionQuery`, with its code when it has one.
#[derive(Clone, Debug)]
pub struct QueryFailure {
    pub code: Option<String>,
    pub message: String,
}

/// The subagent lifecycle events (`subagent/start`, `subagent/end`).
#[derive(Clone, Debug)]
pub enum LifecycleEvent {
    Start(Value),
    End(Value),
}

/// The model facts `assertImageCapable` reads.
#[derive(Clone, Debug, Default)]
pub struct ModelFacts {
    pub input_modalities: Option<Vec<String>>,
}

pub trait SubagentHost: Send + Sync {
    /// `ctx.agents.get(id)`.
    fn agent(&self, id: &str) -> Option<AgentRc>;
    /// `ctx.agents.list()`.
    fn agents(&self) -> Vec<AgentRc>;
    /// `ctx.sessions?.get(id) !== undefined`.
    fn session_open(&self, id: &str) -> Result<bool, Failure>;
    /// Whether `ctx.sessions` exists.
    fn has_sessions(&self) -> bool;
    /// `ownerCtx.agents.create(options)`.
    fn create_agent(&self, options: CreateChild) -> BoxFuture<'static, Result<OwnedChild, Failure>>;
    /// `ownerCtx.agents.resume(options)`.
    fn resume_agent(&self, options: ResumeChild) -> BoxFuture<'static, Result<OwnedChild, Failure>>;
    /// The manager's owner scope (`ctx.plugin(activationOwner)`): a global
    /// `session/event` listener and `agent/disposed`, in a scope that
    /// outlives every child. The returned disposer ends the scope.
    fn own_listeners(&self, listeners: OwnerListeners) -> Result<OwnerScope, Failure>;
    /// The tool invocation's own calling agent (`exec.agent`), not a lookup
    /// by id: a replaced agent stays distinct from the live one.
    fn caller(&self, agent: &AgentRef) -> AgentRc;
    /// Whether `sessionPersistence` exists.
    fn has_persistence(&self) -> bool;
    /// `sessionPersistence.stat(id)`: the stored Session's stat (with its
    /// header), if any.
    fn stat(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<Option<Value>, Failure>>;
    /// `persistence.open(id, 'read')` then `read(seq, 1)`: the stored header
    /// and the event at `seq`.
    fn read_event(&self, id: &str, seq: u64) -> BoxFuture<'static, Result<(Value, Option<Value>), Failure>>;
    /// Whether `sessionQuery` exists.
    fn has_session_query(&self) -> bool;
    /// `sessionQuery.observeSession(id, { signal })`.
    fn observe_session(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<Observation, QueryFailure>>;
    /// Whether `llm` exists.
    fn has_llm(&self) -> bool;
    /// `llm.resolveCallConfig(selection, signal)`.
    fn resolve_call_config(&self, selection: &ModelSelection, signal: Signal) -> BoxFuture<'static, Result<(), Failure>>;
    /// `llm.resolveModelInfo(provider, model, signal)`.
    fn resolve_model_info(&self, provider: &str, model: &str, signal: Signal) -> BoxFuture<'static, Result<ModelFacts, Failure>>;
    /// `llm.isModelInCatalog(provider, model)`.
    fn is_model_in_catalog(&self, provider: &str, model: &str) -> BoxFuture<'static, Result<bool, Failure>>;
    /// `ctx.workingDirectory.ensure(agent, signal)`.
    fn ensure_working_directory(&self, agent: &AgentRc, signal: Signal) -> BoxFuture<'static, Result<String, Failure>>;
    /// The scoped lifecycle dispatch (`createLifecycleEmitter`), keyed by
    /// the tree root; listener failures are contained and logged.
    /// The LLM catalog reads of `list_subagent_models` (spine ask 19);
    /// `None` without an `llm` service.
    fn llm_catalog(&self) -> Option<Arc<dyn super::tool_list_models::LlmCatalog>> {
        None
    }
    fn emit_lifecycle(&self, event: LifecycleEvent, root: &AgentRc);
    /// `ctx.logger.warn(message)`.
    fn warn(&self, message: &str);
}

/// The ending of every interim refusal of a missing host API.
pub const HOST_UNAVAILABLE_SUFFIX: &str = ", which this host does not provide yet";

fn unavailable(api: &str) -> Failure {
    SubagentError::new(
        format!("continuable subagents require {api}{HOST_UNAVAILABLE_SUFFIX}"),
        SubagentErrorCode::ContinuationUnavailable,
    )
    .into()
}

/// The interim host over today's spine: the `agents` service of
/// plugins/agent_loop.rs and the context's optional services.
pub struct SpineHost {
    me: Weak<SpineHost>,
    ctx: Context,
    observer: Option<Arc<dyn ObserveSession>>,
    /// The manager's `activationOwner` scope (`this.ownerCtx`) while it
    /// lives: the owner of every child agent this host creates or resumes.
    owner: Mutex<Option<Context>>,
}

/// `sessionQuery.observeSession` as the host binds it (the session-host
/// package's `SessionObserver`, adapted by `session_host_binding.rs`).
pub trait ObserveSession: Send + Sync {
    fn observe(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<Observation, QueryFailure>>;
}

impl SpineHost {
    pub fn new(ctx: Context) -> Arc<Self> {
        Arc::new_cyclic(|me| Self { me: me.clone(), ctx, observer: None, owner: Mutex::new(None) })
    }

    /// A host whose `sessionQuery` is `observer`.
    pub fn with_observer(ctx: Context, observer: Arc<dyn ObserveSession>) -> Arc<Self> {
        Arc::new_cyclic(|me| Self { me: me.clone(), ctx, observer: Some(observer), owner: Mutex::new(None) })
    }

    /// A view of a registered agent. Views are not cached (a cached view
    /// would keep its agent alive); identity is the spine handle's.
    fn wrap(&self, agent: Arc<Agent>) -> AgentRc {
        Arc::new(SpineAgent { handle: agent, host: self.ctx.clone() })
    }

    /// The exact agent behind `handle`: the registered one if it is that
    /// agent, otherwise a detached view that no liveness check accepts.
    fn view(&self, handle: &AgentRef) -> AgentRc {
        let registered = self.ctx.get::<Agents>("agents").and_then(|agents| agents.get(&handle.id()));
        match registered {
            Some(live) if std::ptr::addr_eq(Arc::as_ptr(&live), Arc::as_ptr(handle)) => self.wrap(live),
            _ => Arc::new(DetachedAgent { handle: handle.clone() }),
        }
    }
}

/// The `sessionQuery` service as this family reads it: whoever composes the
/// session host provides `ctx.provide("sessionQuery", SessionQueryService(..))`
/// (see `session_host_binding::observer`).
pub struct SessionQueryService(pub Arc<dyn ObserveSession>);

impl SpineHost {
    /// `ctx.get('sessionQuery')` at use time; an explicit observer wins.
    fn query(&self) -> Option<Arc<dyn ObserveSession>> {
        self.observer.clone().or_else(|| {
            self.ctx.get::<SessionQueryService>("sessionQuery").map(|service| service.0.clone())
        })
    }
}

/// `installSubagentArchiveAdmission(scope.ctx, residentAncestors, identityOf)`.
fn install_archive_admission(
    ctx: &Context,
    host: Weak<SpineHost>,
    resident_ancestors: Arc<dyn Fn(&AgentRc) -> Option<Vec<String>> + Send + Sync>,
) -> Result<(), String> {
    use super::archive_admission::{
        archived_ancestor, header_ancestors, running_descendants, session_activity, session_stop, ActivityNext,
        WorkspaceRegistryService, WorkspaceSessionActivity, WorkspaceSessionStop,
    };
    use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
    let running = {
        let (host, resident_ancestors) = (host.clone(), resident_ancestors.clone());
        Arc::new(move |session_id: &str| -> Vec<AgentRc> {
            let Some(host) = host.upgrade() else { return Vec::new() };
            running_descendants(host.as_ref(), &*resident_ancestors, session_id)
        })
    };
    let activity = running.clone();
    ctx.on::<WorkspaceSessionActivity>(Arc::new(move |session_id: String, next: ActivityNext| {
        let running = activity(&session_id);
        Box::pin(async move {
            let rest = next().await?;
            Ok(session_activity(&running, rest))
        })
    }))?;
    let (stop, stop_host) = (running, host.clone());
    ctx.on::<WorkspaceSessionStop>(Arc::new(move |session_id: &str| {
        if let Some(host) = stop_host.upgrade() {
            session_stop(host.as_ref(), &stop(session_id));
        }
    }))?;
    ctx.on::<AgentPreStep>(Arc::new(move |step: Arc<PreStep>, next: PreStepNext| {
        let reject = host.upgrade().is_some_and(|host| {
            let archived = host.ctx.get::<WorkspaceRegistryService>("workspaceRegistry").map(|registry| (registry.0)());
            let Some(archived) = archived else { return false };
            let agent = host.view(&step.agent);
            let ancestors = resident_ancestors(&agent).unwrap_or_else(|| header_ancestors(host.as_ref(), &agent));
            archived_ancestor(&ancestors, Some(&archived))
        });
        if reject {
            Box::pin(async { Ok(PreStepDecision::Reject) })
        } else {
            next()
        }
    }))?;
    Ok(())
}

/// `activationOwner`: the manager's scope for its global listeners.
struct ActivationOwner {
    install: Mutex<Option<Box<dyn FnOnce(&Context) -> Result<(), String> + Send>>>,
}

impl crate::plugin_host::Plugin for ActivationOwner {
    fn name(&self) -> &str {
        "activationOwner"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        match self.install.lock().unwrap().take() {
            Some(install) => install(ctx),
            None => Err("activationOwner applies once".into()),
        }
    }
}

impl SpineHost {
    /// `ctx.sessions` as the spine composes it: the Session store
    /// `sessionPersistence` (the original's `sessions` service).
    fn sessions(&self) -> Option<Arc<SessionPersistence>> {
        self.ctx.get::<SessionPersistence>("sessionPersistence")
    }
}

impl SubagentHost for SpineHost {
    fn agent(&self, id: &str) -> Option<AgentRc> {
        let agents = self.ctx.get::<Agents>("agents")?;
        agents.get(id).map(|agent| self.wrap(agent))
    }
    fn agents(&self) -> Vec<AgentRc> {
        let Some(agents) = self.ctx.get::<Agents>("agents") else { return Vec::new() };
        agents.list().iter().filter_map(|agent| agents.get(&agent.id())).map(|agent| self.wrap(agent)).collect()
    }
    fn session_open(&self, id: &str) -> Result<bool, Failure> {
        // `ctx.sessions?.get(id) !== undefined`: the spine's Session store is
        // `sessionPersistence`; a Session is live while its writer is bound.
        Ok(self.sessions().is_some_and(|sessions| sessions.is_live(id)))
    }
    fn has_sessions(&self) -> bool {
        self.sessions().is_some()
    }
    fn create_agent(&self, options: CreateChild) -> BoxFuture<'static, Result<OwnedChild, Failure>> {
        let agents = self.ctx.get::<Agents>("agents");
        let owner = self.owner_ctx();
        let failed: Arc<Mutex<Option<Failure>>> = Arc::default();
        let session_id = options.session_id.clone();
        let spine = CreateAgentOptions {
            session_id: options.session_id,
            meta: agent_meta(&options.meta),
            // A fresh (unseeded) child has no inherited prefix.
            inherited_event_count: options.seed.as_ref().map(|_| options.inherited_event_count),
            seed: options.seed.map(|seed| seed.iter().map(|event| (**event).clone()).collect()),
            parent_source: options.parent_source,
            agent_options: spine_options(&options.agent_options),
            signal: Some(options.signal),
            setup: Some(self.spine_setup(options.setup, failed.clone())),
        };
        let host = self.ctx.clone();
        Box::pin(async move {
            let agents = agents.ok_or_else(|| Failure::Other("the agents service is unavailable".into()))?;
            let owner = owner?;
            let created = agents.create_with(&owner, spine).await;
            adopt_child(host, agents, owner, session_id, created, failed).await
        })
    }
    fn resume_agent(&self, options: ResumeChild) -> BoxFuture<'static, Result<OwnedChild, Failure>> {
        let agents = self.ctx.get::<Agents>("agents");
        let owner = self.owner_ctx();
        let failed: Arc<Mutex<Option<Failure>>> = Arc::default();
        let session_id = options.session_id.clone();
        let spine = ResumeAgentOptions {
            session_id: options.session_id,
            agent_options: spine_options(&options.agent_options),
            signal: Some(options.signal),
            setup: Some(self.spine_setup(options.setup, failed.clone())),
        };
        let host = self.ctx.clone();
        Box::pin(async move {
            let agents = agents.ok_or_else(|| Failure::Other("the agents service is unavailable".into()))?;
            let owner = owner?;
            let created = agents.resume_with(&owner, spine).await;
            adopt_child(host, agents, owner, session_id, created, failed).await
        })
    }
    fn own_listeners(&self, listeners: OwnerListeners) -> Result<OwnerScope, Failure> {
        use crate::plugin_host::registries::agents::{AgentDisposed, SessionEvent};
        let host = self.me.clone();
        let install = move |ctx: &Context| -> Result<(), String> {
            if let Some(me) = host.upgrade() {
                *me.owner.lock().unwrap() = Some(ctx.clone());
                let forget = host.clone();
                ctx.effect(move || {
                    if let Some(me) = forget.upgrade() {
                        me.owner.lock().unwrap().take();
                    }
                })?;
            }
            let (events, on_event) = (host.clone(), listeners.on_event);
            ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if let Some(host) = events.upgrade() {
                    on_event(&host.view(agent), event)
                }
            }))?;
            let (disposals, on_disposed) = (host.clone(), listeners.on_disposed);
            ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
                if let Some(host) = disposals.upgrade() {
                    on_disposed(&host.view(agent))
                }
            }))?;
            install_archive_admission(ctx, host, listeners.resident_ancestors)
        };
        let owner = ActivationOwner { install: Mutex::new(Some(Box::new(install))) };
        let fiber = self
            .ctx
            .plugin(Arc::new(owner), Value::Null, crate::plugin_host::context::Scope::default())
            .map_err(Failure::Other)?;
        let ctx = self.ctx.clone();
        Ok(Box::new(move || fiber.stop(&ctx)))
    }
    fn caller(&self, agent: &AgentRef) -> AgentRc {
        self.view(agent)
    }
    fn has_persistence(&self) -> bool {
        self.ctx.has("sessionPersistence")
    }
    fn stat(&self, id: &str, _signal: Signal) -> BoxFuture<'static, Result<Option<Value>, Failure>> {
        // `sessionPersistence.stat(id)`: the stored header, if any.
        let stored = match self.sessions() {
            Some(sessions) => sessions.stat(id).map_err(Failure::Other),
            None => Err(Failure::Other("the sessionPersistence service is unavailable".into())),
        };
        Box::pin(async move { stored })
    }
    fn read_event(&self, id: &str, seq: u64) -> BoxFuture<'static, Result<(Value, Option<Value>), Failure>> {
        // `persistence.open(id, 'read')` then `read(seq, 1)`.
        let read = match self.sessions() {
            Some(sessions) => sessions
                .read_events(id, seq, 1)
                .map(|(header, events)| (session_header(header), events.into_iter().next()))
                .map_err(Failure::Other),
            None => Err(Failure::Other("the sessionPersistence service is unavailable".into())),
        };
        Box::pin(async move { read })
    }
    fn has_session_query(&self) -> bool {
        self.query().is_some()
    }
    fn observe_session(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<Observation, QueryFailure>> {
        match self.query() {
            Some(observer) => observer.observe(id, signal),
            None => Box::pin(async {
                Err(QueryFailure { code: None, message: "sessionQuery is not provided".into() })
            }),
        }
    }
    fn has_llm(&self) -> bool {
        self.ctx.has("llm")
    }
    fn resolve_call_config(&self, _selection: &ModelSelection, _signal: Signal) -> BoxFuture<'static, Result<(), Failure>> {
        Box::pin(async { Err(unavailable("llm.resolveCallConfig (spine ask 19)")) })
    }
    fn resolve_model_info(&self, _provider: &str, _model: &str, _signal: Signal) -> BoxFuture<'static, Result<ModelFacts, Failure>> {
        Box::pin(async { Err(unavailable("llm.resolveModelInfo input modalities (spine ask 19)")) })
    }
    fn is_model_in_catalog(&self, _provider: &str, _model: &str) -> BoxFuture<'static, Result<bool, Failure>> {
        Box::pin(async { Err(unavailable("llm.isModelInCatalog (spine ask 19)")) })
    }
    fn ensure_working_directory(&self, agent: &AgentRc, signal: Signal) -> BoxFuture<'static, Result<String, Failure>> {
        let service = crate::plugin_host::registries::working_directory::working_directory(&self.ctx);
        let handle = agent.handle();
        Box::pin(async move {
            let service = service.ok_or_else(|| Failure::Other("the workingDirectory service is unavailable".into()))?;
            let handle = handle.ok_or_else(|| Failure::Other("the agent has no spine handle".into()))?;
            service.ensure(&handle, Some(signal)).await.map_err(Failure::Other)
        })
    }
    fn llm_catalog(&self) -> Option<Arc<dyn super::tool_list_models::LlmCatalog>> {
        self.ctx.has("llm").then(|| Arc::new(UnlistedCatalog) as Arc<dyn super::tool_list_models::LlmCatalog>)
    }
    fn emit_lifecycle(&self, event: LifecycleEvent, root: &AgentRc) {
        match event {
            LifecycleEvent::Start(info) => super::lifecycle::emit_scoped(&self.ctx, true, &info, &root.id()),
            LifecycleEvent::End(info) => super::lifecycle::emit_scoped(&self.ctx, false, &info, &root.id()),
        }
    }
    fn warn(&self, message: &str) {
        self.ctx.warn(message);
    }
}

/// A stored header in the form `session.header` has (the log's first
/// line, `type: "session"`), so a durable read compares equal to it.
fn session_header(mut header: Value) -> Value {
    if let Some(fields) = header.as_object_mut() {
        fields.entry("type").or_insert_with(|| "session".into());
    }
    header
}

/// `CreateAgentOptions.meta` from `childSessionMeta`'s JSON form.
fn agent_meta(meta: &Value) -> AgentMeta {
    let text = |key: &str| meta.get(key).and_then(Value::as_str).map(str::to_owned);
    AgentMeta {
        cwd: text("cwd"),
        parent_session: text("parentSession"),
        is_seeded: meta.get("isSeeded").and_then(Value::as_bool).unwrap_or(false),
        origin: text("origin"),
        delegation_depth: meta.get("delegationDepth").and_then(Value::as_u64).unwrap_or(0),
        agent_preset: text("agentPreset"),
    }
}

/// The spine's `AgentOptions` (an explicitly undefined effort is absent).
fn spine_options(options: &AgentOptions) -> crate::plugin_host::registries::agents::AgentOptions {
    crate::plugin_host::registries::agents::AgentOptions {
        provider: options.provider.clone(),
        model: options.model.clone(),
        reasoning_effort: options.effort().map(str::to_owned),
        max_tokens: options.max_tokens,
        subagent_depth: options.subagent_depth,
    }
}

/// `agent.options` as the subagent packages read it.
fn from_spine_options(options: &crate::plugin_host::registries::agents::AgentOptions) -> AgentOptions {
    AgentOptions {
        provider: options.provider.clone(),
        model: options.model.clone(),
        reasoning_effort: options.reasoning_effort.clone().map(Some),
        max_tokens: options.max_tokens,
        subagent_depth: options.subagent_depth,
    }
}

/// The refusal of a child creation without a live owner scope.
const OWNER_ENDED: &str = "the subagent manager's activation owner scope has ended";

fn owner_live(owner: &Context) -> bool {
    owner.fiber().state() == crate::plugin_host::fiber::FiberState::Active
}

/// A child published under `owner`: if the owner ended while the child was
/// being set up (its disposal could not reach the child), dispose the child
/// and fail instead of returning an unowned agent.
async fn adopt_child(
    host: Context,
    agents: Arc<Agents>,
    owner: Context,
    session_id: String,
    created: Result<Arc<Agent>, String>,
    failed: Arc<Mutex<Option<Failure>>>,
) -> Result<OwnedChild, Failure> {
    let agent = match created {
        Ok(agent) => agent,
        Err(error) => {
            // The spine ties the child to its owner last; an owner that ended
            // meanwhile refuses that, leaving the published child behind.
            // The id was unclaimed when creation began, so it is this child.
            if !owner_live(&owner) {
                if let Some(orphan) = agents.get(&session_id) {
                    let _ = agents.dispose_agent(&orphan).await;
                }
                return Err(Failure::Other(OWNER_ENDED.into()));
            }
            return Err(failed.lock().unwrap().take().unwrap_or(Failure::Other(error)));
        }
    };
    if !owner_live(&owner) {
        let _ = agents.dispose_agent(&agent).await;
        return Err(Failure::Other(OWNER_ENDED.into()));
    }
    Ok(owned_child(host, agents, agent))
}

/// The `AgentHandle` of a created or resumed child: `dispose` disposes
/// exactly this agent (a replacement under its id is left alone).
fn owned_child(host: Context, agents: Arc<Agents>, agent: Arc<Agent>) -> OwnedChild {
    let disposed = agent.clone();
    OwnedChild {
        agent: Arc::new(SpineAgent { handle: agent, host }),
        dispose: Arc::new(move || {
            let (agents, agent) = (agents.clone(), disposed.clone());
            Box::pin(async move { agents.dispose_agent(&agent).await.map_err(Failure::Other) })
        }),
    }
}

impl SpineHost {
    /// `this.ownerCtx`: the live activation owner scope. Children are never
    /// created outside it: once it ended (or before it exists) creation fails.
    fn owner_ctx(&self) -> Result<Context, Failure> {
        self.owner
            .lock()
            .unwrap()
            .clone()
            .filter(owner_live)
            .ok_or_else(|| Failure::Other(OWNER_ENDED.into()))
    }

    /// `setup(childCtx, child)` over the spine's agent-scoped context. The
    /// spine reports a setup failure as text; the original failure (with
    /// its code) is kept in `failed` for the caller.
    fn spine_setup(&self, setup: ChildSetup, failed: Arc<Mutex<Option<Failure>>>) -> AgentSetup {
        let host = self.ctx.clone();
        Box::new(move |ctx: Context, agent: AgentRef| {
            let scope: Arc<dyn ChildScope> = Arc::new(SpineChildScope { ctx, agent: agent.clone() });
            let child: AgentRc = Arc::new(SpineAgent { handle: agent, host });
            let running = setup(scope, child);
            Box::pin(async move {
                running.await.map_err(|error| {
                    let text = error.message();
                    *failed.lock().unwrap() = Some(error);
                    text
                })
            })
        })
    }
}

/// A token for one tool execution (`exec` identity) from its call id.
fn exec_token(call_id: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    call_id.hash(&mut hasher);
    hasher.finish()
}

/// The child's agent-scoped context inside `setup`: every registration is
/// receiver-scoped to the child and withdrawn when it disposes.
struct SpineChildScope {
    ctx: Context,
    agent: AgentRef,
}

/// A [`ScopedTool`] as a spine tool handler.
struct ScopedToolHandler {
    tool: ScopedTool,
}

impl ScopedToolHandler {
    fn run(&self, call: &ToolInvocation, parent: Option<&str>) -> crate::plugin_host::registries::tools::ToolOutcome {
        use crate::plugin_host::registries::tools::ToolOutcome;
        use std::sync::atomic::{AtomicBool, Ordering};
        let concluded = Arc::new(AtomicBool::new(false));
        let exec = ToolExec {
            token: exec_token(&call.call_id),
            parent: parent.map(exec_token),
            name: call.name.clone(),
            conclude_turn: {
                let concluded = concluded.clone();
                Arc::new(move || concluded.store(true, Ordering::SeqCst))
            },
        };
        match (self.tool.execute)(call.arguments.clone(), &exec) {
            Ok(value) => ToolOutcome {
                concludes_turn: concluded.load(Ordering::SeqCst),
                ..ToolOutcome::success(self.tool.render.clone(), value)
            },
            Err(error) => ToolOutcome::failure(error.message(), None),
        }
    }
}

use crate::plugin_host::registries::tools::ToolInvocation;

impl crate::plugin_host::registries::tools::ToolHandler for ScopedToolHandler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
        let outcome = self.run(&call, None);
        Box::pin(async move { outcome })
    }
    fn execute_in(
        &self,
        call: ToolInvocation,
        scope: crate::plugin_host::registries::tools::ToolScope,
    ) -> BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
        let outcome = self.run(&call, scope.exec.parent.as_deref());
        Box::pin(async move { outcome })
    }
    fn output_schema(&self) -> Option<Value> {
        Some(self.tool.output_schema.clone())
    }
}

/// The `ToolExec` a policy listener sees for `exec`.
fn policy_exec(exec: &crate::plugin_host::registries::tools::ToolExecution) -> ToolExec {
    ToolExec {
        token: exec_token(&exec.call_id),
        parent: exec.parent.as_deref().map(exec_token),
        name: exec.name.clone(),
        conclude_turn: Arc::new(|| {}),
    }
}

impl ChildScope for SpineChildScope {
    fn register_tool(&self, tool: ScopedTool) -> Result<(), Failure> {
        use crate::plugin_host::registries::tools::{ToolDefinition, Tools};
        let tools = self.ctx.get::<Tools>("tools").ok_or_else(|| Failure::Other("the tools service is unavailable".into()))?;
        let definition = ToolDefinition {
            name: tool.name.clone(),
            description: tool.description.clone(),
            parameters: tool.parameters.clone(),
            defer_loading: false,
        };
        tools.register(&self.ctx, definition, Some(Arc::new(ScopedToolHandler { tool }))).map(drop).map_err(Failure::Other)
    }
    fn guard(&self, guard: Arc<dyn Fn(&ToolExec) -> Option<String> + Send + Sync>) -> Result<(), Failure> {
        // `tools.guard(fn)` as a receiver-scoped `tools/pre-execute` denial.
        use crate::plugin_host::registries::tools::{PreToolDecision, ToolExecution, ToolsPreExecute};
        self.ctx
            .on::<ToolsPreExecute>(Arc::new(move |exec: Arc<ToolExecution>, next| {
                match guard(&policy_exec(&exec)) {
                    Some(reason) => Box::pin(async move { Ok(PreToolDecision::Deny { reason, info: None }) }),
                    None => next(),
                }
            }))
            .map(drop)
            .map_err(Failure::Other)
    }
    fn on_tool_result(&self, listener: Arc<dyn Fn(&ToolExec, bool) + Send + Sync>) -> Result<(), Failure> {
        use crate::plugin_host::registries::tools::{ToolExecution, ToolOutcome, ToolsResult};
        self.ctx
            .on::<ToolsResult>(Arc::new(move |exec: &ToolExecution, outcome: &ToolOutcome| {
                listener(&policy_exec(exec), outcome.is_error)
            }))
            .map(drop)
            .map_err(Failure::Other)
    }
    fn restrict(&self, _restriction: ToolRestriction) -> Result<(), Failure> {
        Err(Failure::Other(format!("tools.restrict{HOST_UNAVAILABLE_SUFFIX}")))
    }
    fn section(&self, name: &str, order: &str, text: &str) -> Result<(), Failure> {
        use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
        let prompt = self
            .ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or_else(|| Failure::Other("the systemPrompt service is unavailable".into()))?;
        let order = crate::plugins::core::section_order(order).map_err(Failure::Other)?;
        let section = PromptSection { name: name.to_owned(), order, text: Text::Static(text.to_owned()), interpolate: false };
        prompt.section(&self.ctx, section).map(drop).map_err(Failure::Other)
    }
    fn context(&self, name: &str, order: &str, text: &str) -> Result<(), Failure> {
        use crate::plugin_host::registries::system_prompt::{PromptContext, SystemPrompt, Text};
        let prompt = self
            .ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or_else(|| Failure::Other("the systemPrompt service is unavailable".into()))?;
        let order = crate::plugins::core::context_order(order).map_err(Failure::Other)?;
        let context = PromptContext { name: name.to_owned(), order, text: Text::Static(text.to_owned()), interpolate: false };
        prompt.context(&self.ctx, context).map(drop).map_err(Failure::Other)
    }
    fn has_working_directory(&self) -> bool {
        crate::plugin_host::registries::working_directory::working_directory(&self.ctx).is_some()
    }
    fn set_working_directory(&self, cwd: &str, signal: Signal) -> BoxFuture<'static, Result<(), Failure>> {
        let service = crate::plugin_host::registries::working_directory::working_directory(&self.ctx);
        let (agent, cwd) = (self.agent.clone(), cwd.to_owned());
        Box::pin(async move {
            let service = service.ok_or_else(|| Failure::Other("the workingDirectory service is unavailable".into()))?;
            service.set(&agent, &cwd, Some(signal)).await.map(drop).map_err(Failure::Other)
        })
    }
    fn has_agent_presets(&self) -> bool {
        self.ctx.has("agentPresets")
    }
    fn mount_preset(&self, _preset: &str) -> BoxFuture<'static, Result<(), Failure>> {
        Box::pin(async { Err(unavailable("agentPresets.mount")) })
    }
    fn compose_from(&self, _parent: &AgentRc) -> Result<(), Failure> {
        Err(unavailable("agentPresets.composeFrom"))
    }
}

/// A spine agent seen through [`HostAgent`]: the handle of a registered
/// agent, or of a child inside its `setup` (announced, not yet listed).
struct SpineAgent {
    handle: AgentRef,
    /// The service context: `agent/disposed` is dispatched after the
    /// agent's own scope stopped, so its listeners live here.
    host: Context,
}

impl SpineAgent {
    fn h(&self) -> &dyn AgentHandle {
        &*self.handle
    }

    /// The registered agent behind this handle (its inbox), also while it
    /// is inside its creation `setup`.
    fn live(&self) -> Result<Arc<Agent>, Failure> {
        self.host
            .get::<Agents>("agents")
            .and_then(|agents| agents.registered(&self.handle))
            .ok_or_else(|| Failure::Other(format!("agent \"{}\" is not registered", self.handle.id())))
    }
}

impl HostAgent for SpineAgent {
    fn id(&self) -> String {
        self.h().id()
    }
    fn header(&self) -> Value {
        self.h().header()
    }
    fn seq(&self) -> u64 {
        self.h().seq()
    }
    fn inherited_event_count(&self) -> u64 {
        self.h().inherited_event_count()
    }
    fn snapshot_events(&self) -> Vec<Arc<Value>> {
        self.h().snapshot_events(0, None)
    }
    fn append(&self, kind: &str, data: Value) -> Result<u64, Failure> {
        self.h().append(kind, data, None, false).map_err(Failure::Other)
    }
    fn is_idle(&self) -> bool {
        self.h().status() == crate::plugin_host::registries::AgentStatusKind::Idle
    }
    fn when_idle(&self) -> BoxFuture<'static, ()> {
        self.h().when_idle()
    }
    fn followup(&self, message: Value) -> Result<(), Failure> {
        self.h().followup(message).map_err(Failure::Other)
    }
    fn steer(&self, message: Value) -> Result<(), Failure> {
        self.h().steer(message).map_err(Failure::Other)
    }
    fn inject(&self, message: Value) -> Result<(), Failure> {
        self.h().inject(message).map_err(Failure::Other)
    }
    fn cancel(&self, kind: CancelKind, keep_inbox: bool) -> Result<(), Failure> {
        let cause = match kind {
            CancelKind::User => CancelCause::User,
            CancelKind::Parent => CancelCause::Parent,
        };
        self.h().cancel(cause, keep_inbox).map_err(Failure::Other)
    }
    fn inbox_pending(&self) -> Result<usize, Failure> {
        use crate::session_inbox::InboxTarget;
        let inbox = self.live()?.session().inbox().map_err(Failure::Other)?;
        Ok(inbox.queue(InboxTarget::NextStep).len() + inbox.queue(InboxTarget::NextTurn).len())
    }
    fn run_maintenance(&self, task: MaintenanceTask) -> Result<BoxFuture<'static, Result<(), Failure>>, Failure> {

        use std::sync::atomic::{AtomicBool, Ordering};
        use std::task::Poll;
        // The task's own failure travels beside the spine's string result.
        let failed: Arc<Mutex<Option<Failure>>> = Arc::default();
        let ran = Arc::new(AtomicBool::new(false));
        let job: crate::plugin_host::registries::MaintenanceJob = {
            let (failed, ran) = (failed.clone(), ran.clone());
            Box::new(move |_signal: Signal| {
                ran.store(true, Ordering::Relaxed);
                Box::pin(async move {
                    match task().await {
                        Ok(()) => Ok(Value::Null),
                        Err(error) => {
                            let text = error.message();
                            *failed.lock().unwrap() = Some(error);
                            Err(text)
                        }
                    }
                })
            })
        };
        let settle = move |result: Result<Value, String>| -> Result<(), Failure> {
            result.map(drop).map_err(|text| failed.lock().unwrap().take().unwrap_or(Failure::Other(text)))
        };
        let mut maintained = self.h().run_maintenance(job);
        // `agent.runMaintenance` refuses a busy agent synchronously: poll once
        // so that refusal is returned here, before any await.
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        match maintained.as_mut().poll(&mut cx) {
            Poll::Ready(Err(text)) if !ran.load(Ordering::Relaxed) => Err(Failure::Other(text)),
            Poll::Ready(result) => {
                let settled = settle(result);
                Ok(Box::pin(async move { settled }))
            }
            Poll::Pending => Ok(Box::pin(async move { settle(maintained.await) })),
        }
    }
    fn options(&self) -> Result<AgentOptions, Failure> {
        Ok(from_spine_options(&self.h().options()))
    }
    fn model_current(&self) -> Result<Option<ModelSelection>, Failure> {
        Ok(self.h().model_current().map(|selection| ModelSelection {
            provider: selection.provider,
            model: selection.model,
            reasoning_effort: selection.reasoning_effort,
        }))
    }
    fn model_select(&self, selection: &ModelSelection) -> Result<(), Failure> {
        let selection = crate::plugin_host::registries::agents::ModelSelection {
            provider: selection.provider.clone(),
            model: selection.model.clone(),
            reasoning_effort: selection.reasoning_effort.clone(),
        };
        self.h().model_select(&selection).map_err(Failure::Other)
    }
    fn flush(&self) -> BoxFuture<'static, Result<bool, Failure>> {
        // `ctx.sessions.flush(agent.session)`: the agent's own Session.
        let flushing = self.h().flush();
        Box::pin(async move { flushing.await.map_err(Failure::Other) })
    }
    fn is_active(&self) -> bool {
        // `agent.ctx.fiber.state === FiberState.ACTIVE`.
        self.h().context().fiber().state() == crate::plugin_host::fiber::FiberState::Active
    }
    fn on(&self, event: AgentEvent, listener: AgentListener) -> Result<Subscription, Failure> {
        use crate::plugin_host::registries::agents::{
            AgentDisposed, AgentError, AgentInboxClaimed, AgentInboxDiscarded, AgentInboxInserted, SessionEvent,
        };
        // Listeners live in the agent's own scope and hear only this agent;
        // `agent/disposed` comes after that scope stopped, so it is heard
        // from the service context.
        let ctx = if event == AgentEvent::Disposed { self.host.clone() } else { self.h().context() };
        let target = Arc::as_ptr(&self.handle) as *const () as usize;
        let mine = move |agent: &AgentRef| Arc::as_ptr(agent) as *const () as usize == target;
        let registered = match event {
            AgentEvent::Error => ctx.on::<AgentError>(Arc::new(move |agent: &AgentRef, _: u64, _: u64, _: &str| {
                if mine(agent) {
                    listener(None)
                }
            })),
            AgentEvent::InboxInserted => ctx.on::<AgentInboxInserted>(Arc::new(move |agent: &AgentRef, _: &Value| {
                if mine(agent) {
                    listener(None)
                }
            })),
            AgentEvent::InboxClaimed => {
                ctx.on::<AgentInboxClaimed>(Arc::new(move |agent: &AgentRef, _: &Value, _: u64| {
                    if mine(agent) {
                        listener(None)
                    }
                }))
            }
            AgentEvent::InboxDiscarded => {
                ctx.on::<AgentInboxDiscarded>(Arc::new(move |agent: &AgentRef, _: &Value| {
                    if mine(agent) {
                        listener(None)
                    }
                }))
            }
            AgentEvent::SessionEvent => ctx.on::<SessionEvent>(Arc::new(move |agent: &AgentRef, event: &Value| {
                if mine(agent) {
                    listener(Some(event))
                }
            })),
            AgentEvent::Disposed => ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
                if mine(agent) {
                    listener(None)
                }
            })),
        };
        registered.map(|effect| Subscription::new(move || effect.dispose())).map_err(Failure::Other)
    }
    fn next_step_ids(&self) -> Result<Vec<String>, Failure> {
        use crate::session_inbox::InboxTarget;
        let inbox = self.live()?.session().inbox().map_err(Failure::Other)?;
        Ok(inbox.queue(InboxTarget::NextStep).iter().map(|message| String::from_utf16_lossy(&message.id().0)).collect())
    }
    fn policy_facts(&self) -> Result<PolicyFacts, Failure> {
        // `captureDelegatedPolicyOverrides(parent)`: `parent.ctx.get(..)?.…`;
        // an absent service gives no override.
        use crate::plugins::permissions::{PermissionPresetService, SandboxPolicyService};
        let ctx = self.h().context();
        let permission_preset = match ctx.get::<PermissionPresetService>("permissionPresets") {
            Some(presets) => Some(presets.current(&self.handle).map_err(Failure::Other)?),
            None if ctx.has("permissionPresets") => {
                return Err(unavailable("permissionPresets.current for a bridged presets service"))
            }
            None => None,
        };
        let sandbox_override = match ctx.get::<SandboxPolicyService>("sandboxPolicy") {
            Some(policy) => policy.override_of(&self.handle).map_err(Failure::Other)?.map(|mode| mode.as_str().to_owned()),
            None if ctx.has("sandboxPolicy") => {
                return Err(unavailable("sandboxPolicy.overrideOf for a bridged sandbox policy"))
            }
            None => None,
        };
        Ok(PolicyFacts { permission_preset, sandbox_override, has_approval: ctx.has("approval") })
    }
    fn handle(&self) -> Option<AgentRef> {
        Some(self.handle.clone())
    }
}

/// An agent handle that is not (or no longer) the registered agent under
/// its id: it keeps its identity, and every operation refuses.
struct DetachedAgent {
    handle: AgentRef,
}

fn detached() -> Failure {
    Failure::Other("the agent is no longer live".into())
}

impl HostAgent for DetachedAgent {
    fn id(&self) -> String {
        self.handle.id()
    }
    fn header(&self) -> Value {
        self.handle.header()
    }
    fn seq(&self) -> u64 {
        self.handle.snapshot_events(0, None).len() as u64 + self.handle.inherited_event_count()
    }
    fn inherited_event_count(&self) -> u64 {
        self.handle.inherited_event_count()
    }
    fn snapshot_events(&self) -> Vec<Arc<Value>> {
        self.handle.snapshot_events(0, None)
    }
    fn append(&self, _kind: &str, _data: Value) -> Result<u64, Failure> {
        Err(detached())
    }
    fn is_idle(&self) -> bool {
        self.handle.status() == crate::plugin_host::registries::AgentStatusKind::Idle
    }
    fn when_idle(&self) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
    fn followup(&self, _message: Value) -> Result<(), Failure> {
        Err(detached())
    }
    fn steer(&self, _message: Value) -> Result<(), Failure> {
        Err(detached())
    }
    fn inject(&self, _message: Value) -> Result<(), Failure> {
        Err(detached())
    }
    fn cancel(&self, _kind: CancelKind, _keep_inbox: bool) -> Result<(), Failure> {
        Err(detached())
    }
    fn inbox_pending(&self) -> Result<usize, Failure> {
        Err(detached())
    }
    fn run_maintenance(&self, _task: MaintenanceTask) -> Result<BoxFuture<'static, Result<(), Failure>>, Failure> {
        Err(detached())
    }
    fn options(&self) -> Result<AgentOptions, Failure> {
        Err(detached())
    }
    fn model_current(&self) -> Result<Option<ModelSelection>, Failure> {
        Err(detached())
    }
    fn model_select(&self, _selection: &ModelSelection) -> Result<(), Failure> {
        Err(detached())
    }
    fn flush(&self) -> BoxFuture<'static, Result<bool, Failure>> {
        Box::pin(async { Err(detached()) })
    }
    fn is_active(&self) -> bool {
        false
    }
    fn on(&self, _event: AgentEvent, _listener: AgentListener) -> Result<Subscription, Failure> {
        Err(detached())
    }
    fn next_step_ids(&self) -> Result<Vec<String>, Failure> {
        Err(detached())
    }
    fn policy_facts(&self) -> Result<PolicyFacts, Failure> {
        Err(detached())
    }
    fn handle(&self) -> Option<AgentRef> {
        Some(self.handle.clone())
    }
}

/// The spine's `llm` without catalog reads (spine ask 19).
struct UnlistedCatalog;

fn unlisted(api: &str) -> Failure {
    Failure::Other(format!("subagent model discovery requires {api}, which this host does not provide yet (spine ask 19)"))
}

impl super::tool_list_models::LlmCatalog for UnlistedCatalog {
    fn list_providers(&self) -> Result<Vec<super::tool_list_models::ProviderInfo>, Failure> {
        Err(unlisted("llm.listProviders"))
    }
    fn list_models(&self, _provider: &str) -> BoxFuture<'static, Result<Vec<super::tool_list_models::ModelInfo>, Failure>> {
        Box::pin(async { Err(unlisted("llm.listModels")) })
    }
    fn resolve_model_info(
        &self,
        _provider: &str,
        _model: &str,
        _signal: Signal,
    ) -> BoxFuture<'static, Result<super::tool_list_models::ModelInfo, Failure>> {
        Box::pin(async { Err(unlisted("llm.resolveModelInfo")) })
    }
}
