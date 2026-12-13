//! The subagent tree manager (packages/subagent/subagent/src/manager.ts):
//! resident activations, startup tracking, capacity, names, delivery,
//! settlement and teardown. Host access goes through interim_host.rs.
use super::activation::{
    any_signal, capture_local_result, fold_local_result, observe_local_failure, throw_if_aborted,
    AbortController, Activation, ActivationKind, ActivationPool, ChildLock, Deferred, Delivery, LocalState,
    SlotRelease, SubagentRun,
};
use super::assistant_output::AssistantOutputFold;
use super::catalog::{catalog_names, external_catalog_fact, local_catalog_fact, SubagentCatalogProjection};
use super::child_agent::{
    child_session_meta, resolve_child_agent_options, resolve_child_depth, DelegatedPolicyOverrides,
    SUBAGENT_DELEGATION_CONTEXT,
};
use super::consumed_work::ConsumedWork;
use super::continuation_messages::{
    create_agent_message, create_settlement_message, create_user_message, with_result_delivery_guidance,
};
use super::descriptor::{fold_subagent_descriptor, snapshot_subagent_descriptor, Descriptor, ToolFilter};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{
    agent_key, same_agent, AgentEvent, AgentRc, ChildScope, ChildSetup, CreateChild, HostAgent, LifecycleEvent,
    Observation, OwnedChild, OwnerListeners, OwnerScope, ResumeChild, SubagentHost, ToolRestriction,
};
use super::model_selection::{require_initial_model, restoration_options};
use super::names::{agent_address, join_agent_path, parent_agent_path, SiblingNameReservation, SiblingNameReservations, ROOT_AGENT_NAME};
use super::projection::{Identity, SubagentIdentityProjection};
use super::structured::{attach_structured_runtime, StructuredAttachment};
use super::types::{AgentOptions, ModelSelection, StopReason, SubagentResult};
use crate::plugin_host::registries::projections::ProjectionDefinition;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use indexmap::IndexMap;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

/// `deployment:persona-prefix` (packages/core/system-prompt).
pub const PERSONA_PREFIX_SECTION: &str = "deployment:persona-prefix";

/// `SubagentActivationSpec`.
#[derive(Clone)]
pub struct ActivationSpec {
    pub provider: String,
    pub label: String,
    pub name: Option<String>,
    pub child_id: Option<String>,
    pub signal: Signal,
    pub delivery: Delivery,
    pub cwd: Option<String>,
    pub agent_preset: Option<String>,
    pub prompt: Vec<Value>,
    pub parent: AgentRc,
    pub agent_options: Option<AgentOptions>,
    pub output_schema: Option<Value>,
    pub max_depth: Option<u64>,
}

/// `ResolvedSubagentStartRequest` for external providers.
#[derive(Clone)]
pub struct ResolvedStartRequest {
    pub cwd: String,
    pub agent_preset: Option<String>,
    pub label: String,
    pub prompt: Vec<Value>,
    pub parent: AgentRc,
    pub signal: Signal,
    pub agent_options: Option<AgentOptions>,
    pub output_schema: Option<Value>,
    pub max_depth: Option<u64>,
}

/// `ContinuableCreateRequest`.
#[derive(Clone)]
pub struct ContinuableCreateRequest {
    pub cwd: String,
    pub session_id: String,
    pub parent: AgentRc,
    pub signal: Signal,
}

/// `ContinuableCreateSpec`.
#[derive(Clone, Default)]
pub struct ContinuableCreateSpec {
    pub seed: Option<Vec<Arc<Value>>>,
}

/// `SubagentActivation` (with `messageId` for local starts).
#[derive(Clone)]
pub struct ActivationReceipt {
    pub child_id: String,
    pub name: String,
    pub message_id: Option<String>,
    pub result: Deferred<Result<SubagentResult, Failure>>,
    pub dispose: Arc<dyn Fn() -> BoxFuture<'static, Result<(), Failure>> + Send + Sync>,
}

/// `SubagentInterruptAuthority`.
#[derive(Clone)]
pub enum Authority {
    User,
    Ancestor(AgentRc),
}

/// `SubagentMemberNames`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNames {
    pub self_name: String,
    pub parent: Option<String>,
}

/// `SubagentCapacity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    pub running: usize,
    pub limit: u64,
}

/// `ChildComposition`.
#[derive(Clone, Default)]
pub struct ChildComposition {
    pub agent_preset: Option<String>,
    pub persona: Option<String>,
    pub tool_filter: Option<ToolFilter>,
}

/// How a message reaches a member (`ChildDeliveryOptions`).
#[derive(Clone)]
pub struct DeliveryOptions {
    /// `queue` (follow-up) or `steer`.
    pub steer: bool,
    pub source: Value,
    pub signal: Signal,
    pub authorize: Option<Arc<dyn Fn() -> Result<(), Failure> + Send + Sync>>,
    pub on_accepted: Option<Arc<dyn Fn() + Send + Sync>>,
}

pub type Prepare =
    Arc<dyn Fn(ContinuableCreateRequest) -> BoxFuture<'static, Result<ContinuableCreateSpec, Failure>> + Send + Sync>;
pub type Start = Arc<dyn Fn(ResolvedStartRequest) -> BoxFuture<'static, Result<SubagentRun, Failure>> + Send + Sync>;

struct LocalCreate {
    parent: AgentRc,
    cwd: String,
    seed: Option<Vec<Arc<Value>>>,
    meta: Value,
    inherited_event_count: u64,
    delegated: DelegatedPolicyOverrides,
    descriptor: Descriptor,
    initial_model: ModelSelection,
}

enum MaterializeKind {
    Local {
        child_id: String,
        create: Option<LocalCreate>,
        agent_options: AgentOptions,
        composition: ChildComposition,
        output_schema: Option<Value>,
        maintenance: bool,
    },
    External {
        start: Arc<dyn Fn(Signal) -> BoxFuture<'static, Result<SubagentRun, Failure>> + Send + Sync>,
    },
}

struct MaterializeInputs {
    provider: String,
    root: AgentRc,
    ancestors: Vec<String>,
    path: Option<String>,
    signal: Signal,
    delivery: Delivery,
    kind: MaterializeKind,
}

struct Materialization {
    root: AgentRc,
    settled: Deferred<()>,
    controller: AbortController,
}

/// A capacity slot not yet owned by an activation: released on drop.
struct SlotHold(Option<SlotRelease>);

impl Drop for SlotHold {
    fn drop(&mut self) {
        if let Some(release) = self.0.take() {
            release();
        }
    }
}

/// Removes and settles a tracked startup when its future ends or is dropped.
struct TrackedStartup {
    manager: Arc<SubagentManager>,
    materialization: Arc<Materialization>,
}

impl Drop for TrackedStartup {
    fn drop(&mut self) {
        self.manager.lock().materializations.retain(|item| !Arc::ptr_eq(item, &self.materialization));
        self.materialization.settled.settle(());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettlementState {
    Closed,
    Retry,
    Wait,
    Ready,
}

#[derive(Default)]
struct ManagerState {
    resident: IndexMap<String, Arc<Activation>>,
    root_pools: HashMap<usize, (Weak<dyn HostAgent>, Arc<ActivationPool>)>,
    materializations: Vec<Arc<Materialization>>,
    closing_roots: Vec<AgentRc>,
    draining: bool,
}

/// Whether `error` is the interim host's permanent refusal of an API it
/// does not provide (not transient contention).
fn is_host_unavailable(error: &Failure) -> bool {
    error.subagent_code() == Some(SubagentErrorCode::ContinuationUnavailable)
        && error.message().ends_with(super::interim_host::HOST_UNAVAILABLE_SUFFIX)
}

fn failure_message(error: &Failure) -> String {
    error.message()
}

/// The `cause` chain of a failure as `errorChain` renders it.
fn error_chain(error: &Failure) -> String {
    let mut text = error.message();
    let mut cause = match error {
        Failure::Subagent(subagent) => subagent.cause.as_deref().cloned(),
        _ => None,
    };
    while let Some(next) = cause {
        text.push_str(&format!(" <- {}", next.message()));
        cause = match &next {
            Failure::Subagent(subagent) => subagent.cause.as_deref().cloned(),
            _ => None,
        };
    }
    text
}

/// Whether accepted input is still queued. An unknown inbox counts as
/// pending, so nothing settles or completes on invented state.
fn pending_input(agent: &AgentRc) -> bool {
    agent.inbox_pending().map_or(true, |pending| pending > 0)
}

fn content_has_image(content: &[Value]) -> bool {
    content.iter().any(|block| block["type"] == "image")
}

/// The identity of an agent's own Session (`identityProjection.stateOf`).
pub fn identity_of(agent: &AgentRc) -> Option<Identity> {
    let definition = SubagentIdentityProjection;
    let mut state = definition.init(&agent.header(), agent.inherited_event_count());
    for event in agent.snapshot_events() {
        definition.apply(&mut state, &event);
    }
    state.identity
}

/// An agent's own catalog rows (`catalogProjection.stateOf` + `wire.view`).
pub fn catalog_of(agent: &AgentRc) -> Result<Vec<Value>, Failure> {
    let definition = SubagentCatalogProjection;
    let mut state = definition.init(&agent.header(), agent.inherited_event_count());
    for event in agent.snapshot_events() {
        definition.apply(&mut state, &event);
    }
    state.entries().map_err(Failure::Other)
}

/// `applyChildComposition(childCtx, parent, composition)`.
pub async fn apply_child_composition(
    scope: &Arc<dyn ChildScope>,
    parent: Option<&AgentRc>,
    composition: &ChildComposition,
) -> Result<(), Failure> {
    if let Some(preset) = &composition.agent_preset {
        if !scope.has_agent_presets() {
            return Err(SubagentError::new(
                "selecting a child agent preset requires the agent-presets service",
                SubagentErrorCode::PresetUnavailable,
            )
            .into());
        }
        scope.mount_preset(preset).await?;
        return apply_child_overrides(scope, composition);
    }
    if let Some(parent) = parent {
        if scope.has_agent_presets() {
            scope.compose_from(parent)?;
        }
    }
    apply_child_overrides(scope, composition)
}

fn apply_child_overrides(scope: &Arc<dyn ChildScope>, composition: &ChildComposition) -> Result<(), Failure> {
    scope.context("subagent:delegation", "SUBAGENT_DELEGATION", SUBAGENT_DELEGATION_CONTEXT)?;
    if let Some(persona) = &composition.persona {
        scope.section(PERSONA_PREFIX_SECTION, "DEPLOYMENT_PERSONA_PREFIX", persona)?;
    }
    if let Some(filter) = &composition.tool_filter {
        scope.restrict(ToolRestriction { allow: filter.allow.clone(), deny: filter.deny.clone() })?;
    }
    Ok(())
}

pub struct SubagentManager {
    me: Weak<SubagentManager>,
    host: Arc<dyn SubagentHost>,
    max_active: Arc<dyn Fn() -> u64 + Send + Sync>,
    state: Mutex<ManagerState>,
    locks: ChildLock,
    names: SiblingNameReservations,
    /// The owner scope of the global listeners; ended after the drain.
    owner: Mutex<Option<OwnerScope>>,
}

type Lock<'a> = std::sync::MutexGuard<'a, ManagerState>;

impl SubagentManager {
    /// `new SubagentManager(ctx, host, maxActiveSubagents)`: the owner scope's
    /// listeners outlive every activation, including one whose child another
    /// owner disposed.
    pub fn new(
        host: Arc<dyn SubagentHost>,
        max_active: Arc<dyn Fn() -> u64 + Send + Sync>,
    ) -> Result<Arc<Self>, Failure> {
        let manager = Arc::new_cyclic(|me| Self {
            me: me.clone(),
            host: host.clone(),
            max_active,
            state: Mutex::default(),
            locks: ChildLock::default(),
            names: SiblingNameReservations::default(),
            owner: Mutex::new(None),
        });
        let folding = Arc::downgrade(&manager);
        let disposals = Arc::downgrade(&manager);
        let ancestry = Arc::downgrade(&manager);
        let owner = host.own_listeners(OwnerListeners {
            on_event: Arc::new(move |agent: &AgentRc, event: &Value| {
                let Some(manager) = folding.upgrade() else { return };
                let Some(activation) = manager.resident(&agent.id()) else { return };
                if activation.agent().is_some_and(|child| same_agent(&child, agent)) {
                    if let Some(state) = activation.local_state() {
                        fold_local_result(&mut state.lock().unwrap(), event);
                    }
                }
            }),
            on_disposed: Arc::new(move |agent: &AgentRc| {
                let Some(manager) = disposals.upgrade() else { return };
                let activation = {
                    let mut state = manager.lock();
                    state.closing_roots.retain(|root| !same_agent(root, agent));
                    state.resident.get(&agent.id()).cloned()
                };
                if let Some(activation) = activation {
                    if activation.agent().is_some_and(|child| same_agent(&child, agent)) {
                        let manager = manager.clone();
                        tokio::spawn(async move {
                            let done = manager.close(&activation, false);
                            if let Err(error) = done.wait().await {
                                manager.report_teardown_failure(&activation, &error);
                            }
                        });
                    }
                }
            }),
            resident_ancestors: Arc::new(move |agent: &AgentRc| {
                let manager = ancestry.upgrade()?;
                let activation = manager.resident(&agent.id())?;
                activation.agent().filter(|child| same_agent(child, agent)).map(|_| activation.ancestors.clone())
            }),
        })?;
        *manager.owner.lock().unwrap() = Some(owner);
        Ok(manager)
    }

    /// The manager's teardown (its `ctx.effect`): drain, then end the owner
    /// scope even when the drain failed.
    pub async fn teardown(&self) -> Result<(), Failure> {
        let drained = self.drain().await;
        if let Some(owner) = self.owner.lock().unwrap().take() {
            owner();
        }
        drained
    }

    fn this(&self) -> Arc<Self> {
        self.me.upgrade().expect("live manager")
    }

    fn lock(&self) -> Lock<'_> {
        self.state.lock().unwrap()
    }

    fn resident(&self, id: &str) -> Option<Arc<Activation>> {
        self.lock().resident.get(id).cloned()
    }

    fn is_live(&self, agent: &AgentRc) -> bool {
        self.host.agent(&agent.id()).is_some_and(|live| same_agent(&live, agent))
    }

    // ---- authority ----

    /// `interrupt(targetSessionId, authority)`.
    pub fn interrupt(&self, target: &str, authority: &Authority) -> Result<(), Failure> {
        if let Authority::Ancestor(caller) = authority {
            if !self.is_live(caller) {
                return Err(SubagentError::new(
                    format!("interrupting \"{target}\" requires the exact live ancestor agent"),
                    SubagentErrorCode::Unauthorized,
                )
                .into());
            }
            if caller.id() == target {
                return Err(SubagentError::new(
                    format!("agent \"{}\" cannot interrupt itself", caller.id()),
                    SubagentErrorCode::Unauthorized,
                )
                .into());
            }
        }
        let Some(activation) = self.resident(target) else { return Ok(()) };
        if let Authority::Ancestor(caller) = authority {
            let root = self.root_of(caller)?;
            if !same_agent(&root, &activation.root) || !activation.ancestors.contains(&caller.id()) {
                return Err(SubagentError::new(
                    format!("subagent \"{target}\" is not a live descendant of agent \"{}\"", caller.id()),
                    SubagentErrorCode::Unauthorized,
                )
                .into());
            }
        }
        if activation.closing().is_some() {
            return Ok(());
        }
        let kind = match authority {
            Authority::User => super::interim_host::CancelKind::User,
            Authority::Ancestor(_) => super::interim_host::CancelKind::Parent,
        };
        match &activation.kind {
            ActivationKind::Local { handle, .. } => handle.agent.cancel(kind, true)?,
            ActivationKind::External { controller, .. } => {
                controller.abort();
                let manager = self.this();
                tokio::spawn(async move {
                    let _ = manager.dispose(&activation).wait().await;
                });
            }
        }
        Ok(())
    }

    /// `drain()`: refuse new work, abort startups, dispose every activation.
    pub async fn drain(&self) -> Result<(), Failure> {
        let pending = {
            let mut state = self.lock();
            state.draining = true;
            state.materializations.clone()
        };
        for item in &pending {
            item.controller.abort();
        }
        for item in &pending {
            item.settled.wait().await;
        }
        let resident: Vec<_> = self.lock().resident.values().cloned().collect();
        self.dispose_roots(resident, "activation(s)").await
    }

    /// `waitForTreeWork(root)`: whether any tree work was observed.
    pub async fn wait_for_tree_work(&self, root: &AgentRc) -> Result<bool, Failure> {
        if !same_agent(&self.root_of(root)?, root) {
            return Ok(false);
        }
        let mut observed = false;
        loop {
            let (pending, children) = {
                let state = self.lock();
                let pending: Vec<_> =
                    state.materializations.iter().filter(|item| same_agent(&item.root, root)).cloned().collect();
                let children: Vec<_> =
                    state.resident.values().filter(|item| same_agent(&item.root, root)).cloned().collect();
                (pending, children)
            };
            observed |= children.iter().any(|item| item.agent().is_some_and(|agent| !agent.is_idle()));
            for item in &children {
                if let Some(agent) = item.agent() {
                    agent.when_idle().await;
                }
            }
            let mut waits: Vec<BoxFuture<'static, ()>> = Vec::new();
            for item in &pending {
                let settled = item.settled.clone();
                waits.push(Box::pin(async move { settled.wait().await }));
            }
            for item in &children {
                let result = item.result.clone();
                let settle: BoxFuture<'static, ()> = Box::pin(async move {
                    let _ = result.wait().await;
                });
                let Some(agent) = item.agent() else {
                    waits.push(settle);
                    continue;
                };
                if item.closing().is_some() {
                    waits.push(settle);
                    continue;
                }
                if !agent.is_idle() {
                    waits.push(agent.when_idle());
                    continue;
                }
                let failed = item.local_state().is_some_and(|state| state.lock().unwrap().failure_at.is_some());
                if !failed && pending_input(&agent) {
                    continue;
                }
                let poke = item.poke().expect("local poke");
                waits.push(Box::pin(async move {
                    tokio::select! {
                        () = settle => {}
                        () = poke.wait() => {}
                    }
                }));
            }
            if !waits.is_empty() {
                observed = true;
                for wait in waits {
                    wait.await;
                }
                continue;
            }
            let more = {
                let state = self.lock();
                state.materializations.iter().any(|item| {
                    same_agent(&item.root, root) && !pending.iter().any(|seen| Arc::ptr_eq(seen, item))
                }) || state.resident.values().any(|item| {
                    same_agent(&item.root, root) && !children.iter().any(|seen| Arc::ptr_eq(seen, item))
                })
            };
            if more {
                continue;
            }
            return Ok(observed);
        }
    }

    /// `drainDescendants(parents)`: close the given roots' trees.
    pub async fn drain_descendants(&self, parents: &[AgentRc]) -> Result<(), Failure> {
        let mut roots: Vec<AgentRc> = Vec::new();
        for parent in parents {
            if self.is_live(parent)
                && self.root_of(parent).is_ok_and(|root| same_agent(&root, parent))
                && !roots.iter().any(|root| same_agent(root, parent))
            {
                roots.push(parent.clone());
            }
        }
        let in_roots = |agent: &AgentRc| roots.iter().any(|root| same_agent(root, agent));
        let (pending, targets) = {
            let mut state = self.lock();
            for root in &roots {
                state.closing_roots.push(root.clone());
            }
            let pending: Vec<_> = state.materializations.iter().filter(|item| in_roots(&item.root)).cloned().collect();
            let targets: Vec<_> = state.resident.values().filter(|item| in_roots(&item.root)).cloned().collect();
            (pending, targets)
        };
        for item in &pending {
            item.controller.abort();
        }
        let disposal = self.dispose_roots(targets, "scoped activation(s)");
        let settled = async {
            for item in &pending {
                item.settled.wait().await;
            }
        };
        let (disposed, ()) = tokio::join!(disposal, settled);
        disposed
    }

    // ---- local and external starts ----

    /// `startLocal(spec, prepare)`.
    pub async fn start_local(&self, spec: ActivationSpec, prepare: Prepare) -> Result<ActivationReceipt, Failure> {
        let parent = spec.parent.clone();
        self.assert_admitting(&parent)?;
        let (root, ancestors) = self.ancestry_for_child(&parent)?;
        let reservation = self.reserve_name(&parent, spec.name.as_deref())?;
        let path = join_agent_path(self.path_of(&parent, &root).as_deref(), Some(&reservation.name));
        let result = self.start_local_named(spec, prepare, root, ancestors, &reservation, path).await;
        reservation.release();
        result
    }

    async fn start_local_named(
        &self,
        spec: ActivationSpec,
        prepare: Prepare,
        root: AgentRc,
        ancestors: Vec<String>,
        reservation: &SiblingNameReservation,
        path: Option<String>,
    ) -> Result<ActivationReceipt, Failure> {
        let manager = self.this();
        let name = reservation.name.clone();
        let start_root = root.clone();
        self.track_startup(&start_root, &spec.signal.clone(), move |signal| {
            Box::pin(async move { manager.start_local_body(spec, prepare, root, ancestors, name, path, signal).await })
        })
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn start_local_body(
        self: Arc<Self>,
        spec: ActivationSpec,
        prepare: Prepare,
        root: AgentRc,
        ancestors: Vec<String>,
        name: String,
        path: Option<String>,
        signal: Signal,
    ) -> Result<ActivationReceipt, Failure> {
        let parent = spec.parent.clone();
        let check_persistence = spec.delivery == Delivery::Parent;
        if check_persistence {
            self.require_persistence()?;
        }
        let has_persistence = self.host.has_persistence();
        let child_id = spec.child_id.clone().unwrap_or_else(crate::plugins::new_id);
        self.assert_child_id_available(&child_id)?;
        let parent_options = parent.options()?;
        let child_depth = resolve_child_depth(
            parent_options.subagent_depth.map(|depth| depth as f64),
            parent.header()["delegationDepth"].as_u64(),
            spec.max_depth,
        )?;
        let parent_for_delegation =
            super::child_agent::parent_agent_options_for_delegation(&parent_options, parent.model_current()?.as_ref());
        let agent_options = resolve_child_agent_options(&parent_for_delegation, spec.agent_options.as_ref(), child_depth);
        let initial_model = require_initial_model(&agent_options)?;
        let descriptor = snapshot_subagent_descriptor(&spec.provider, &spec.label);
        let facts = parent.policy_facts()?;
        let delegated = DelegatedPolicyOverrides::capture(
            facts.permission_preset.as_deref(),
            facts.sandbox_override.as_deref(),
            facts.has_approval,
        );
        if let Some(requested) = &spec.agent_options {
            if requested.provider.is_some() || requested.model.is_some() || requested.effort().is_some() {
                self.validate_model_selection(&initial_model, &signal).await?;
            }
        }
        let cwd = self.resolve_directory(&parent, spec.cwd.as_deref(), &signal).await?;
        let prepared = prepare(ContinuableCreateRequest {
            session_id: child_id.clone(),
            cwd: cwd.clone(),
            parent: parent.clone(),
            signal: signal.clone(),
        })
        .await?;
        throw_if_aborted(&signal)?;
        self.assert_admitting(&parent)?;
        let inherited_event_count = prepared.seed.as_ref().map_or(0, |seed| seed.len() as u64);
        let manager = self.clone();
        let lock_id = child_id.clone();
        let established: Arc<Mutex<Option<Arc<Activation>>>> = Arc::default();
        let established_slot = established.clone();
        let message_id = self
            .locks
            .run(&lock_id, async move {
                throw_if_aborted(&signal)?;
                manager.assert_admitting(&parent)?;
                manager.assert_child_id_available(&child_id)?;
                if spec.child_id.is_some() && has_persistence {
                    let persisted = manager.host.stat(&child_id, signal.clone()).await?;
                    throw_if_aborted(&signal)?;
                    manager.assert_admitting(&parent)?;
                    manager.assert_child_id_available(&child_id)?;
                    if persisted.is_some() {
                        return Err(SubagentError::new(
                            format!("subagent \"{child_id}\" already exists"),
                            SubagentErrorCode::DuplicateChild,
                        )
                        .into());
                    }
                }
                let meta = child_session_meta(
                    &parent.header(),
                    child_depth,
                    prepared.seed.is_some(),
                    spec.agent_preset.as_deref(),
                    None,
                );
                let activation = manager
                    .materialize(MaterializeInputs {
                        provider: spec.provider.clone(),
                        root: root.clone(),
                        ancestors: ancestors.clone(),
                        path: path.clone(),
                        signal: signal.clone(),
                        delivery: spec.delivery,
                        kind: MaterializeKind::Local {
                            child_id: child_id.clone(),
                            create: Some(LocalCreate {
                                parent: parent.clone(),
                                cwd,
                                seed: prepared.seed.clone(),
                                meta,
                                inherited_event_count,
                                delegated,
                                descriptor: descriptor.clone(),
                                initial_model,
                            }),
                            agent_options,
                            composition: ChildComposition {
                                agent_preset: spec.agent_preset.clone(),
                                ..ChildComposition::default()
                            },
                            output_schema: spec.output_schema.clone(),
                            maintenance: false,
                        },
                    })
                    .await?;
                *established_slot.lock().unwrap() = Some(activation.clone());
                let child = activation.require_local()?;
                let child_header = child.header();
                let task = create_agent_message(
                    &parent.id(),
                    &agent_address(manager.path_of(&parent, &root).as_deref(), &parent.id()),
                    spec.prompt.clone(),
                );
                let content = task["content"].as_array().cloned().unwrap_or_default();
                let content =
                    if spec.delivery != Delivery::Caller { with_result_delivery_guidance(content) } else { content };
                let authorize_parent = parent.clone();
                let authorize_manager = manager.clone();
                let commit_parent = parent.clone();
                let commit_manager = manager.clone();
                manager
                    .submit_materialized(
                        &activation,
                        content,
                        DeliveryOptions {
                            steer: false,
                            source: task["source"].clone(),
                            signal: signal.clone(),
                            authorize: Some(Arc::new(move || authorize_manager.assert_admitting(&authorize_parent))),
                            on_accepted: None,
                        },
                        &root,
                        Some(Box::new(move || {
                            commit_manager.assert_admitting(&commit_parent)?;
                            let created_at = child_header["createdAt"].as_u64().unwrap_or(0);
                            commit_parent.append(
                                "subagent/catalog",
                                local_catalog_fact(&child_header["id"].as_str().unwrap_or_default().to_owned(), created_at, &descriptor_label(&descriptor), &name),
                            )?;
                            Ok(())
                        })),
                    )
                    .await
            })
            .await?;
        let activation = established.lock().unwrap().clone().expect("established activation");
        let mut receipt = self.receipt(&activation);
        receipt.message_id = Some(message_id);
        Ok(receipt)
    }

    /// `startExternal(spec, start)`.
    pub async fn start_external(&self, spec: ActivationSpec, start: Start) -> Result<ActivationReceipt, Failure> {
        let parent = spec.parent.clone();
        self.assert_admitting(&parent)?;
        let (root, ancestors) = self.ancestry_for_child(&parent)?;
        if spec.delivery == Delivery::Caller && spec.name.is_some() {
            return Err(SubagentError::new(
                "agent names require a cataloged child; caller-delivered external runs are not cataloged",
                SubagentErrorCode::UnsupportedCapability,
            )
            .into());
        }
        let reservation = if spec.delivery == Delivery::Parent {
            Some(self.reserve_name(&parent, spec.name.as_deref())?)
        } else {
            None
        };
        let path = join_agent_path(
            self.path_of(&parent, &root).as_deref(),
            reservation.as_ref().map(|reservation| reservation.name.as_str()),
        );
        let name = reservation.as_ref().map(|reservation| reservation.name.clone());
        let manager = self.this();
        let start_root = root.clone();
        let result = self
            .track_startup(&start_root, &spec.signal.clone(), move |signal| {
                Box::pin(async move { manager.start_external_body(spec, start, root, ancestors, name, path, signal).await })
            })
            .await;
        if let Some(reservation) = reservation {
            reservation.release();
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    async fn start_external_body(
        self: Arc<Self>,
        spec: ActivationSpec,
        start: Start,
        root: AgentRc,
        ancestors: Vec<String>,
        name: Option<String>,
        path: Option<String>,
        signal: Signal,
    ) -> Result<ActivationReceipt, Failure> {
        let parent = spec.parent.clone();
        let mut activation: Option<Arc<Activation>> = None;
        let outcome: Result<ActivationReceipt, Failure> = async {
            let cwd = self.resolve_directory(&parent, spec.cwd.as_deref(), &signal).await?;
            let request = ResolvedStartRequest {
                cwd,
                agent_preset: spec.agent_preset.clone(),
                label: spec.label.clone(),
                prompt: spec.prompt.clone(),
                parent: parent.clone(),
                signal: signal.clone(),
                agent_options: spec.agent_options.clone(),
                output_schema: spec.output_schema.clone(),
                max_depth: spec.max_depth,
            };
            let started = self
                .materialize(MaterializeInputs {
                    provider: spec.provider.clone(),
                    root: root.clone(),
                    ancestors: ancestors.clone(),
                    path: path.clone(),
                    signal: signal.clone(),
                    delivery: spec.delivery,
                    kind: MaterializeKind::External {
                        start: Arc::new(move |signal| {
                            let mut request = request.clone();
                            request.signal = signal;
                            start(request)
                        }),
                    },
                })
                .await?;
            activation = Some(started.clone());
            self.assert_admitting(&parent)?;
            throw_if_aborted(&signal)?;
            if let Some(name) = &name {
                parent.append("subagent/catalog", external_catalog_fact(&started.child_id, &spec.label, name))?;
            }
            self.accept(&started);
            Ok(self.receipt(&started))
        }
        .await;
        if let (Err(_), Some(activation)) = (&outcome, &activation) {
            if let Err(cleanup) = self.dispose(activation).wait().await {
                self.host.warn(&format!(
                    "subagent \"{}\" admission rollback failed: {}",
                    activation.child_id,
                    failure_message(&cleanup)
                ));
            }
        }
        outcome
    }

    async fn resolve_directory(&self, parent: &AgentRc, cwd: Option<&str>, signal: &Signal) -> Result<String, Failure> {
        let resolved = match cwd {
            Some(cwd) if super::host_paths::is_absolute(cwd) => cwd.to_owned(),
            _ => {
                let base = self.host.ensure_working_directory(parent, signal.clone()).await?;
                // `path.resolve(base, cwd ?? '.')` in the host flavor.
                super::host_paths::resolve(&[&base, cwd.unwrap_or(".")])
            }
        };
        throw_if_aborted(signal)?;
        Ok(resolved)
    }

    // ---- tree structure ----

    /// `rootOf(caller)`.
    pub fn root_of(&self, caller: &AgentRc) -> Result<AgentRc, Failure> {
        if !self.is_live(caller) {
            return Err(SubagentError::new(
                "subagent tree access requires the exact live caller",
                SubagentErrorCode::Unauthorized,
            )
            .into());
        }
        let identity = identity_of(caller);
        let delegated = caller.header()["origin"] == "subagent"
            || identity.as_ref().is_some_and(|identity| caller.is_own_seq(identity.seq));
        let activation = self.resident(&caller.id());
        if let Some(activation) = &activation {
            if activation.agent().is_some_and(|agent| same_agent(&agent, caller)) && self.is_live(&activation.root) {
                return Ok(activation.root.clone());
            }
        }
        if delegated || activation.is_some() {
            return Err(SubagentError::new("agent has no active runtime owner", SubagentErrorCode::Unauthorized).into());
        }
        Ok(caller.clone())
    }

    fn ancestry_for_child(&self, creator: &AgentRc) -> Result<(AgentRc, Vec<String>), Failure> {
        let root = self.root_of(creator)?;
        let mut ancestors = self.resident(&creator.id()).map(|activation| activation.ancestors.clone()).unwrap_or_default();
        ancestors.push(creator.id());
        Ok((root, ancestors))
    }

    fn reserve_name(&self, parent: &AgentRc, requested: Option<&str>) -> Result<SiblingNameReservation, Failure> {
        self.names.reserve_with(agent_key(parent), || Ok::<_, Failure>(catalog_names(&catalog_of(parent)?)), requested)
    }

    fn path_of(&self, member: &AgentRc, root: &AgentRc) -> Option<String> {
        if same_agent(member, root) {
            Some(String::new())
        } else {
            self.resident(&member.id()).and_then(|activation| activation.path.clone())
        }
    }

    /// `namesOf(agent)`.
    pub fn names_of(&self, agent: &AgentRc) -> Result<MemberNames, Failure> {
        let root = self.root_of(agent)?;
        if same_agent(&root, agent) {
            return Ok(MemberNames { self_name: ROOT_AGENT_NAME.into(), parent: None });
        }
        let activation = self.resident(&agent.id()).expect("resident member");
        let parent_id = activation.ancestors.last().cloned().unwrap_or_default();
        let parent_path = match &activation.path {
            None => {
                if parent_id == root.id() {
                    Some(String::new())
                } else {
                    self.resident(&parent_id).and_then(|parent| parent.path.clone())
                }
            }
            Some(path) => Some(parent_agent_path(path)),
        };
        Ok(MemberNames {
            self_name: agent_address(activation.path.as_deref(), &agent.id()),
            parent: Some(agent_address(parent_path.as_deref(), &parent_id)),
        })
    }

    /// `sendMessage(sender, targetId, content, options)`.
    pub async fn send_message(
        &self,
        sender: &AgentRc,
        target_id: &str,
        content: Vec<Value>,
        signal: Signal,
    ) -> Result<String, Failure> {
        throw_if_aborted(&signal)?;
        let root = self.root_of(sender)?;
        if sender.id() == target_id {
            return Err(SubagentError::new(
                "send_message requires another agent in the subagent tree",
                SubagentErrorCode::Unauthorized,
            )
            .into());
        }
        self.assert_admitting(sender)?;
        let message = create_agent_message(
            &sender.id(),
            &agent_address(self.path_of(sender, &root).as_deref(), &sender.id()),
            content,
        );
        let activation = self.resident(&sender.id());
        let authorize_sender = sender.clone();
        let manager = self.this();
        let target = target_id.to_owned();
        self.deliver_to_member(
            &root,
            target_id,
            message["content"].as_array().cloned().unwrap_or_default(),
            DeliveryOptions {
                steer: true,
                source: message["source"].clone(),
                signal,
                authorize: Some(Arc::new(move || manager.assert_admitting(&authorize_sender))),
                on_accepted: Some(Arc::new(move || {
                    if let Some(activation) = &activation {
                        if activation.ancestors.last() == Some(&target) {
                            if let Some(state) = activation.local_state() {
                                state.lock().unwrap().omit_closing_text = true;
                            }
                        }
                    }
                })),
            },
        )
        .await
    }

    async fn resolve_creation_ancestry(
        &self,
        source: &Observation,
        signal: &Signal,
        root: Option<&AgentRc>,
    ) -> Result<(AgentRc, Vec<String>, Option<String>), Failure> {
        let mut ancestors: Vec<String> = Vec::new();
        let mut names: Vec<Option<String>> = Vec::new();
        let source_id = source.header["id"].as_str().unwrap_or_default().to_owned();
        let mut seen = vec![source_id.clone()];
        let mut header = source.header.clone();
        let mut projections = source.projections.clone();
        let mut inherited = source.inherited_event_count;
        let path_from_root = |names: &[Option<String>]| {
            names.iter().fold(Some(String::new()), |path, name| join_agent_path(path.as_deref(), name.as_deref()))
        };
        loop {
            throw_if_aborted(signal)?;
            let parent_id = header["parentSession"].as_str().map(str::to_owned);
            let identity_seq = projections.as_ref().and_then(|values| values.get("subagent")).and_then(|identity| {
                if identity.is_null() {
                    None
                } else {
                    identity["seq"].as_u64()
                }
            });
            let (Some(parent_id), Some(seq)) = (parent_id, identity_seq) else { break };
            if seq < inherited {
                break;
            }
            if seen.contains(&parent_id) {
                return Err(SubagentError::new("cyclic subagent creation ancestry", SubagentErrorCode::Unauthorized).into());
            }
            seen.push(parent_id.clone());
            let parent = self.observe_continuation(&parent_id, signal).await?;
            let child_id = header["id"].clone();
            let entry = parent
                .projections
                .as_ref()
                .and_then(|values| values.get("subagentCatalog"))
                .and_then(Value::as_array)
                .and_then(|entries| entries.iter().find(|entry| entry["id"] == child_id).cloned());
            let Some(entry) = entry else {
                return Err(SubagentError::new(
                    "subagent is absent from its creator catalog",
                    SubagentErrorCode::Unauthorized,
                )
                .into());
            };
            ancestors.insert(0, parent_id.clone());
            names.insert(0, entry.get("name").and_then(Value::as_str).map(str::to_owned));
            if let Some(root) = root {
                if parent_id == root.id() {
                    return Ok((root.clone(), ancestors, path_from_root(&names)));
                }
            }
            header = parent.header;
            projections = parent.projections;
            inherited = parent.inherited_event_count;
        }
        if root.is_none() && !ancestors.is_empty() && header["origin"] != "subagent" {
            let owner_id = header["id"].as_str().unwrap_or_default().to_owned();
            let owner = self.host.agent(&owner_id);
            match owner {
                Some(owner) if self.root_of(&owner).is_ok_and(|root| same_agent(&root, &owner)) => {
                    return Ok((owner, ancestors, path_from_root(&names)));
                }
                _ => {
                    return Err(SubagentError::new(
                        "subagent tree root is not live",
                        SubagentErrorCode::ContinuationUnavailable,
                    )
                    .into())
                }
            }
        }
        Err(SubagentError::new(
            format!("agent \"{source_id}\" is not a member of this subagent tree"),
            SubagentErrorCode::Unauthorized,
        )
        .into())
    }

    /// `deliverPrompt(childId, content, options)`: a user prompt to a child.
    pub async fn deliver_prompt(
        &self,
        child_id: &str,
        content: Vec<Value>,
        source: Value,
        steer: bool,
        signal: Signal,
    ) -> Result<String, Failure> {
        throw_if_aborted(&signal)?;
        let root = match self.resident(child_id) {
            Some(activation) => activation.root.clone(),
            None => {
                let source = self.observe_continuation(child_id, &signal).await?;
                self.resolve_creation_ancestry(&source, &signal, None).await?.0
            }
        };
        self.deliver_to_member(&root, child_id, content, DeliveryOptions { steer, source, signal, authorize: None, on_accepted: None })
            .await
    }

    /// `selectModel(childId, selection, authority, signal)`.
    pub async fn select_model(
        &self,
        child_id: &str,
        selection: ModelSelection,
        authority: Authority,
        signal: Signal,
    ) -> Result<ModelSelection, Failure> {
        throw_if_aborted(&signal)?;
        let (root, ancestors) = match self.resident(child_id) {
            Some(activation) => (activation.root.clone(), activation.ancestors.clone()),
            None => {
                let source = self.observe_continuation(child_id, &signal).await?;
                let (root, ancestors, _) = self.resolve_creation_ancestry(&source, &signal, None).await?;
                (root, ancestors)
            }
        };
        self.authorize_selection(child_id, &root, &ancestors, &authority)?;
        let manager = self.this();
        let child_id = child_id.to_owned();
        let start_root = root.clone();
        self.track_startup(&start_root, &signal, move |signal| {
            Box::pin(async move {
                loop {
                    let attempt_manager = manager.clone();
                    let (root, ancestors, authority, selection, signal, child) =
                        (root.clone(), ancestors.clone(), authority.clone(), selection.clone(), signal.clone(), child_id.clone());
                    let result: Result<Result<ModelSelection, Deferred<Result<(), Failure>>>, Failure> = manager
                        .locks
                        .run(&child_id, async move {
                            let manager = attempt_manager;
                            throw_if_aborted(&signal)?;
                            manager.authorize_selection(&child, &root, &ancestors, &authority)?;
                            let Some(activation) = manager.resident(&child) else {
                                manager.validate_model_selection(&selection, &signal).await?;
                                let restored = manager.restore_target(&root, &child, &signal, Some(selection.clone())).await?;
                                manager.select_while_maintained(&restored, &selection, &root, &authority).await?;
                                return Ok(Ok(selection));
                            };
                            if !same_agent(&activation.root, &root) {
                                return Err(SubagentError::new(
                                    "target belongs to another subagent tree",
                                    SubagentErrorCode::Unauthorized,
                                )
                                .into());
                            }
                            let agent = activation.require_local()?;
                            manager.validate_model_selection(&selection, &signal).await?;
                            throw_if_aborted(&signal)?;
                            manager.authorize_selection(&child, &root, &activation.ancestors, &authority)?;
                            if let Some(closing) = activation.closing() {
                                return Ok(Err(closing));
                            }
                            manager.record_selection(&agent, &selection).await?;
                            Ok(Ok(selection))
                        })
                        .await;
                    match result? {
                        Ok(selected) => return Ok(selected),
                        Err(closing) => {
                            let _ = closing.wait().await;
                        }
                    }
                }
            })
        })
        .await
    }

    fn authorize_selection(
        &self,
        child_id: &str,
        root: &AgentRc,
        ancestors: &[String],
        authority: &Authority,
    ) -> Result<(), Failure> {
        self.assert_admitting(root)?;
        let Authority::Ancestor(caller) = authority else { return Ok(()) };
        let in_tree = self.root_of(caller).is_ok_and(|caller_root| same_agent(&caller_root, root));
        if caller.id() == child_id || !in_tree || !ancestors.contains(&caller.id()) {
            return Err(SubagentError::new(
                format!("subagent \"{child_id}\" is not a descendant of the selecting agent"),
                SubagentErrorCode::Unauthorized,
            )
            .into());
        }
        self.assert_admitting(caller)
    }

    async fn validate_model_selection(&self, selection: &ModelSelection, signal: &Signal) -> Result<(), Failure> {
        if !self.host.has_llm() {
            return Err(SubagentError::new(
                "cannot validate the selected subagent model because the LLM service is unavailable",
                SubagentErrorCode::ModelUnavailable,
            )
            .into());
        }
        match self.host.resolve_call_config(selection, signal.clone()).await {
            Ok(()) => Ok(()),
            Err(error) => {
                throw_if_aborted(signal)?;
                Err(error)
            }
        }
    }

    async fn select_while_maintained(
        &self,
        activation: &Arc<Activation>,
        selection: &ModelSelection,
        root: &AgentRc,
        authority: &Authority,
    ) -> Result<(), Failure> {
        let outcome: Result<(), Failure> = async {
            let agent = activation.require_local()?;
            let manager = self.this();
            let task_activation = activation.clone();
            let task_agent = agent.clone();
            let task_root = root.clone();
            let task_authority = authority.clone();
            let task_selection = selection.clone();
            let maintained = agent
                .run_maintenance(Box::new(move || {
                    Box::pin(async move {
                        let outcome = async {
                            manager.authorize_selection(
                                &task_activation.child_id,
                                &task_root,
                                &task_activation.ancestors,
                                &task_authority,
                            )?;
                            manager.record_selection(&task_agent, &task_selection).await
                        }
                        .await;
                        let _ = manager.close(&task_activation, false);
                        outcome
                    })
                }))
                .map_err(|error| {
                    Failure::from(
                        SubagentError::new(
                            format!(
                                "subagent \"{}\" received input while restored for model selection; continue it before changing its model",
                                activation.child_id
                            ),
                            SubagentErrorCode::ContinuationUnavailable,
                        )
                        .with_cause(error),
                    )
                })?;
            maintained.await
        }
        .await;
        if let Err(error) = self.close(activation, false).wait().await {
            self.report_teardown_failure(activation, &error);
        }
        outcome
    }

    async fn record_selection(&self, agent: &AgentRc, selection: &ModelSelection) -> Result<(), Failure> {
        self.require_persistence()?;
        let outcome: Result<(), Failure> = async {
            let before = agent.seq();
            agent.model_select(selection)?;
            let appended = agent.seq() > before;
            let recorded_seq = if appended { before } else { agent.seq().saturating_sub(1) };
            if !agent.flush().await? {
                return Err(Failure::Other("no Session durability listener participated".into()));
            }
            let (stored_header, event) = self.host.read_event(&agent.id(), recorded_seq).await?;
            let matches = stored_header == agent.header()
                && event.as_ref().is_some_and(|event| event["seq"].as_u64() == Some(recorded_seq))
                && (!appended
                    || event.as_ref().is_some_and(|event| {
                        event["type"] == "model/selection" && event["data"] == selection.to_json()
                    }));
            if !matches {
                return Err(Failure::Other("the recorded selection is not present in the durable child log".into()));
            }
            Ok(())
        }
        .await;
        outcome.map_err(|error| {
            SubagentError::new(
                format!(
                    "model selection for subagent \"{}\" may have changed, but persistence could not be confirmed; reload its state before retrying",
                    agent.id()
                ),
                SubagentErrorCode::PersistenceUnconfirmed,
            )
            .with_cause(error)
            .into()
        })
    }

    // ---- delivery ----

    fn deliver(&self, activation: &Activation, message: Value, steer: bool) -> Result<(), Failure> {
        if activation.closing().is_some() || activation.maintenance {
            return Err(SubagentError::new(
                "subagent activation is being disposed; the message was not accepted",
                SubagentErrorCode::ActivationClosing,
            )
            .into());
        }
        let agent = activation.require_local()?;
        if activation.structured().is_some_and(|structured| !structured.accepts_input()) {
            return Err(SubagentError::new(
                "subagent is submitting or has submitted its structured result; the message was not accepted",
                SubagentErrorCode::InputClosed,
            )
            .into());
        }
        if steer {
            agent.steer(message)
        } else {
            agent.followup(message)
        }
    }

    fn assert_child_id_available(&self, child_id: &str) -> Result<(), Failure> {
        if self.lock().resident.contains_key(child_id)
            || self.host.agent(child_id).is_some()
            || self.host.session_open(child_id)?
        {
            return Err(SubagentError::new(
                format!("subagent \"{child_id}\" already exists"),
                SubagentErrorCode::DuplicateChild,
            )
            .into());
        }
        Ok(())
    }

    fn send_waking(&self, parent: &AgentRc, message: Value, steer: bool) -> Result<(), Failure> {
        if let Some(activation) = self.resident(&parent.id()) {
            if activation.agent().is_some_and(|agent| same_agent(&agent, parent)) {
                let delivered = self.deliver(&activation, message, steer);
                self.wake(&activation);
                return delivered;
            }
        }
        if steer {
            parent.steer(message)
        } else {
            parent.followup(message)
        }
    }

    fn assert_admitting(&self, agent: &AgentRc) -> Result<(), Failure> {
        let root = if self.lock().draining { None } else { Some(self.root_of(agent)?) };
        match Self::admission_error(&self.lock(), agent, root.as_ref()) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// The refusal of `assertAdmitting(agent)` under the state lock; `root`
    /// is the agent's tree root (absent only while the manager drains).
    fn admission_error(state: &ManagerState, agent: &AgentRc, root: Option<&AgentRc>) -> Option<Failure> {
        let closing = if state.draining {
            Some(None)
        } else {
            root.filter(|root| state.closing_roots.iter().any(|closing| same_agent(closing, root))).map(|root| Some(root.clone()))
        };
        match closing {
            None => state
                .resident
                .get(&agent.id())
                .is_some_and(|activation| activation.closing().is_some())
                .then(|| {
                    SubagentError::new(
                        format!("subagent \"{}\" is closing", agent.id()),
                        SubagentErrorCode::ActivationClosing,
                    )
                    .into()
                }),
            Some(closing) => Some(
                SubagentError::new(
                    match closing {
                        None => "subagents are draining; the operation was not admitted".to_owned(),
                        Some(root) => format!("subagent tree \"{}\" is draining; the operation was not admitted", root.id()),
                    },
                    SubagentErrorCode::Draining,
                )
                .into(),
            ),
        }
    }

    /// `closingTeardownFor(agent)`: `Some(None)` while the manager drains,
    /// `Some(Some(root))` while the agent's tree drains.
    /// Forget `activation` if it is still the resident one under its id.
    fn remove_resident(&self, activation: &Arc<Activation>) {
        let mut state = self.lock();
        if state.resident.get(&activation.child_id).is_some_and(|current| Arc::ptr_eq(current, activation)) {
            state.resident.shift_remove(&activation.child_id);
        }
    }

    fn closing_teardown_for(&self, agent: &AgentRc) -> Result<Option<Option<AgentRc>>, Failure> {
        if self.lock().draining {
            return Ok(Some(None));
        }
        let root = self.root_of(agent)?;
        let closing = self.lock().closing_roots.iter().any(|closing| same_agent(closing, &root));
        Ok(closing.then_some(Some(root)))
    }

    fn materialize(&self, inputs: MaterializeInputs) -> BoxFuture<'static, Result<Arc<Activation>, Failure>> {
        let manager = self.this();
        Box::pin(async move {
            manager.assert_admitting(&inputs.root)?;
            throw_if_aborted(&inputs.signal)?;
            let maintenance = matches!(inputs.kind, MaterializeKind::Local { maintenance: true, .. });
            let release: SlotRelease =
                if maintenance { Arc::new(|| {}) } else { manager.root_pool(&inputs.root).reserve((manager.max_active)())? };
            // Until an activation owns the slot, any exit returns it,
            // including a dropped startup future; the activation takes it
            // over when it is built (materialize_tracked).
            manager.materialize_tracked(inputs, SlotHold(Some(release))).await
        })
    }

    /// `trackStartup(root, signal, start)`.
    async fn track_startup<T: Send + 'static>(
        &self,
        root: &AgentRc,
        signal: &Signal,
        start: impl FnOnce(Signal) -> BoxFuture<'static, Result<T, Failure>>,
    ) -> Result<T, Failure> {
        throw_if_aborted(signal)?;
        let tree_root = self.root_of(root);
        let materialization = Arc::new(Materialization {
            root: root.clone(),
            settled: Deferred::new(),
            controller: AbortController::default(),
        });
        {
            // Admission and tracking are one step: a drain either refuses this
            // startup or waits for it.
            let mut state = self.lock();
            let tree = if state.draining { None } else { Some(tree_root?) };
            if let Some(error) = Self::admission_error(&state, root, tree.as_ref()) {
                return Err(error);
            }
            state.materializations.push(materialization.clone());
        }
        // Settles the tracked startup however it ends, including a dropped future.
        let _tracked = TrackedStartup { manager: self.this(), materialization: materialization.clone() };
        let combined = any_signal(vec![signal.clone(), materialization.controller.signal()]);
        let mut result = start(combined).await;
        if matches!(result, Err(Failure::Aborted)) {
            if let Err(error) = self.assert_admitting(root) {
                result = Err(error);
            }
        }
        result
    }

    fn dispose(&self, activation: &Arc<Activation>) -> Deferred<Result<(), Failure>> {
        self.close(activation, true)
    }

    /// `close(activation, () => finishDisposal(activation, stop))`.
    fn close(&self, activation: &Arc<Activation>, stop: bool) -> Deferred<Result<(), Failure>> {
        let completion = {
            let mut closing = activation.closing.lock().unwrap();
            if let Some(closing) = &*closing {
                return closing.clone();
            }
            let completion = Deferred::new();
            *closing = Some(completion.clone());
            completion
        };
        let manager = self.this();
        let activation = activation.clone();
        let done = completion.clone();
        tokio::spawn(async move {
            let result = manager.finish_disposal(&activation, stop).await;
            done.settle(result);
        });
        completion
    }

    fn close_with(
        &self,
        activation: &Arc<Activation>,
        release: BoxFuture<'static, Result<(), Failure>>,
    ) -> Deferred<Result<(), Failure>> {
        let completion = {
            let mut closing = activation.closing.lock().unwrap();
            if let Some(closing) = &*closing {
                return closing.clone();
            }
            let completion = Deferred::new();
            *closing = Some(completion.clone());
            completion
        };
        let done = completion.clone();
        tokio::spawn(async move {
            done.settle(release.await);
        });
        completion
    }

    async fn dispose_roots(&self, roots: Vec<Arc<Activation>>, subject: &str) -> Result<(), Failure> {
        let disposals: Vec<_> = roots.iter().map(|activation| self.dispose(activation)).collect();
        let mut reasons = Vec::new();
        for disposal in disposals {
            if let Err(error) = disposal.wait().await {
                reasons.push(failure_message(&error));
            }
        }
        if reasons.is_empty() {
            return Ok(());
        }
        Err(SubagentError::new(
            format!("subagent teardown failed for {} {subject}: {}", reasons.len(), reasons.join("; ")),
            SubagentErrorCode::ActivationTeardownFailed,
        )
        .into())
    }

    /// `capacityOf(caller)`.
    pub fn capacity_of(&self, caller: &AgentRc) -> Result<Capacity, Failure> {
        let root = self.root_of(caller)?;
        let running = self
            .lock()
            .root_pools
            .get(&agent_key(&root))
            .filter(|(weak, _)| weak.upgrade().is_some_and(|live| same_agent(&live, &root)))
            .map_or(0, |(_, pool)| pool.size());
        Ok(Capacity { running, limit: (self.max_active)() })
    }

    fn root_pool(&self, root: &AgentRc) -> Arc<ActivationPool> {
        let mut state = self.lock();
        state.root_pools.retain(|_, (weak, _)| weak.strong_count() > 0);
        let key = agent_key(root);
        if let Some((weak, pool)) = state.root_pools.get(&key) {
            if weak.upgrade().is_some_and(|live| same_agent(&live, root)) {
                return pool.clone();
            }
        }
        let pool = Arc::new(ActivationPool::default());
        state.root_pools.insert(key, (Arc::downgrade(root), pool.clone()));
        pool
    }

    async fn materialize_tracked(&self, inputs: MaterializeInputs, mut held: SlotHold) -> Result<Arc<Activation>, Failure> {
        throw_if_aborted(&inputs.signal)?;
        let maintenance;
        let kind = match inputs.kind {
            MaterializeKind::External { start } => {
                maintenance = false;
                let controller = AbortController::default();
                let mut forward = inputs.signal.clone();
                let abort = { let controller = controller.clone(); move || controller.abort() };
                let forwarder = tokio::spawn(async move {
                    if forward.wait_for(|value| *value).await.is_ok() {
                        abort();
                    }
                });
                let started = start(controller.signal()).await;
                forwarder.abort();
                let run = started?;
                if let Err(error) = self.assert_child_id_available(&run.id) {
                    let _ = (run.dispose)().await;
                    return Err(error);
                }
                ActivationKind::External { run, controller }
            }
            MaterializeKind::Local { child_id, create, agent_options, composition, output_schema, maintenance: held } => {
                maintenance = held;
                let structured_slot: Arc<Mutex<Option<Arc<StructuredAttachment>>>> = Arc::default();
                let setup_slot = structured_slot.clone();
                let setup_signal = inputs.signal.clone();
                let setup_create = create.as_ref().map(|create| {
                    (
                        create.parent.clone(),
                        create.cwd.clone(),
                        create.descriptor.to_json(),
                        create.initial_model.to_json(),
                        create.delegated.clone(),
                    )
                });
                let setup: ChildSetup = Box::new(move |scope: Arc<dyn ChildScope>, child: AgentRc| {
                    Box::pin(async move {
                        let parent = setup_create.as_ref().map(|(parent, ..)| parent.clone());
                        if composition.agent_preset.is_some() {
                            apply_child_composition(&scope, parent.as_ref(), &composition).await?;
                        }
                        if let Some((_, cwd, descriptor, initial_model, delegated)) = &setup_create {
                            if let Some(preset) = &composition.agent_preset {
                                child.append("agent-preset/selected", json!({ "agentPreset": preset }))?;
                            }
                            child.append("subagent/descriptor", descriptor.clone())?;
                            child.append("model/selection", initial_model.clone())?;
                            for (kind, data) in delegated.events() {
                                child.append(kind, data)?;
                            }
                            if !scope.has_working_directory() {
                                return Err(SubagentError::new(
                                    "local subagents require the working-directory service",
                                    SubagentErrorCode::WorkingDirectoryUnavailable,
                                )
                                .into());
                            }
                            scope.set_working_directory(cwd, setup_signal.clone()).await?;
                        }
                        if composition.agent_preset.is_none() {
                            apply_child_composition(&scope, parent.as_ref(), &composition).await?;
                        }
                        if let Some(schema) = &output_schema {
                            let gate = child.clone();
                            let attachment =
                                attach_structured_runtime(&scope, schema, Arc::new(move || gate.inbox_pending().map(|pending| pending == 0)))?;
                            *setup_slot.lock().unwrap() = Some(attachment);
                        }
                        Ok(())
                    })
                });
                let handle: OwnedChild = match create {
                    None => {
                        self.host
                            .resume_agent(ResumeChild {
                                session_id: child_id,
                                agent_options,
                                signal: inputs.signal.clone(),
                                setup,
                            })
                            .await?
                    }
                    Some(create) => {
                        let parent_source = create.seed.as_ref().map(|seed| (create.parent.id(), seed.len() as u64));
                        self.host
                            .create_agent(CreateChild {
                                session_id: child_id,
                                meta: create.meta,
                                seed: create.seed,
                                parent_source,
                                inherited_event_count: create.inherited_event_count,
                                agent_options,
                                signal: inputs.signal.clone(),
                                setup,
                            })
                            .await?
                    }
                };
                let structured = structured_slot.lock().unwrap().clone();
                ActivationKind::Local {
                    handle,
                    structured,
                    state: Mutex::new(LocalState {
                        output: AssistantOutputFold::new(),
                        output_failure: None,
                        work_failure: None,
                        work: ConsumedWork::default(),
                        failure_at: None,
                        poke: Deferred::new(),
                        omit_closing_text: false,
                    }),
                }
            }
        };
        let child_id = match &kind {
            ActivationKind::Local { handle, .. } => handle.agent.id(),
            ActivationKind::External { run, .. } => run.id.clone(),
        };
        // Ownership of the slot moves to the activation here: from now on only
        // its disposal (duplicate, rollback or close) returns the slot.
        let release = held.0.take().expect("the slot is held until the activation exists");
        let activation = Arc::new(Activation {
            release_slot: release,
            child_id: child_id.clone(),
            run_id: crate::plugins::new_id(),
            provider: inputs.provider,
            root: inputs.root.clone(),
            ancestors: inputs.ancestors,
            path: inputs.path,
            delivery: inputs.delivery,
            result: Deferred::new(),
            closing: Mutex::new(None),
            accepted: Mutex::new(false),
            maintenance,
            kind,
        });
        let duplicate = {
            let mut state = self.lock();
            let taken = state.resident.contains_key(&child_id);
            if !taken {
                state.resident.insert(child_id.clone(), activation.clone());
            }
            taken
        };
        if duplicate {
            // Another startup published this id first: dispose this one only.
            // The disposal runs to completion even if this startup is dropped,
            // and the slot is returned only after it.
            let error: Failure =
                SubagentError::new(format!("subagent \"{child_id}\" already exists"), SubagentErrorCode::DuplicateChild).into();
            let (target, failure) = (activation.clone(), error.clone());
            let disposal = tokio::spawn(async move {
                let _ = match &target.kind {
                    ActivationKind::Local { handle, .. } => (handle.dispose)().await,
                    ActivationKind::External { run, .. } => (run.dispose)().await,
                };
                (target.release_slot)();
                target.result.settle(Err(failure));
            });
            let _ = disposal.await;
            return Err(error);
        }
        let published: Result<(), Failure> = (|| {
            self.assert_admitting(&inputs.root)?;
            throw_if_aborted(&inputs.signal)?;
            if let Some(child) = activation.agent() {
                let weak = Arc::downgrade(&activation);
                let manager = self.me.clone();
                let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                    if let (Some(manager), Some(activation)) = (manager.upgrade(), weak.upgrade()) {
                        manager.wake(&activation);
                    }
                });
                observe_local_failure(&activation, wake.clone())?;
                let inserted = wake.clone();
                child.on(AgentEvent::InboxInserted, Arc::new(move |_| inserted()))?;
                let weak = Arc::downgrade(&activation);
                let claimed = wake.clone();
                child.on(
                    AgentEvent::InboxClaimed,
                    Arc::new(move |_| {
                        if let Some(state) = weak.upgrade().as_ref().and_then(|activation| activation.local_state()) {
                            state.lock().unwrap().omit_closing_text = false;
                        }
                        claimed();
                    }),
                )?;
                let discarded = wake.clone();
                child.on(AgentEvent::InboxDiscarded, Arc::new(move |_| discarded()))?;
                let weak = Arc::downgrade(&activation);
                child.on(
                    AgentEvent::SessionEvent,
                    Arc::new(move |event| {
                        if event.is_some_and(|event| event["type"] == "tool/call") {
                            if let Some(state) = weak.upgrade().as_ref().and_then(|activation| activation.local_state()) {
                                state.lock().unwrap().omit_closing_text = false;
                            }
                        }
                    }),
                )?;
            }
            if !activation.maintenance {
                self.host.emit_lifecycle(LifecycleEvent::Start(self.run_info(&activation)), &inputs.root);
            }
            Ok(())
        })();
        if let Err(error) = published {
            let _ = self.rollback_unpublished(&activation, error.clone()).wait().await;
            return Err(error);
        }
        Ok(activation)
    }

    fn run_info(&self, activation: &Activation) -> Value {
        json!({
            "runId": activation.run_id,
            "provider": activation.provider,
            "parentSessionId": activation.ancestors.last(),
            "id": activation.child_id,
            "local": activation.is_local(),
        })
    }

    fn accept(&self, activation: &Arc<Activation>) {
        *activation.accepted.lock().unwrap() = true;
        match &activation.kind {
            ActivationKind::Local { .. } => self.watch_local_settlement(activation.clone()),
            ActivationKind::External { run, .. } => {
                let manager = self.this();
                let activation = activation.clone();
                let result = run.result.clone();
                tokio::spawn(async move {
                    let _ = result.wait().await;
                    if let Err(error) = manager.close(&activation, false).wait().await {
                        manager.report_teardown_failure(&activation, &error);
                    }
                });
            }
        }
    }

    fn rollback_unpublished(&self, activation: &Arc<Activation>, error: Failure) -> Deferred<Result<(), Failure>> {
        let manager = self.this();
        let target = activation.clone();
        self.close_with(
            activation,
            Box::pin(async move {
                let disposed = match &target.kind {
                    ActivationKind::Local { handle, .. } => (handle.dispose)().await,
                    ActivationKind::External { run, .. } => (run.dispose)().await,
                };
                manager.remove_resident(&target);
                (target.release_slot)();
                target.result.settle(Err(error));
                disposed
            }),
        )
    }

    fn wake(&self, activation: &Activation) {
        if let Some(state) = activation.local_state() {
            let mut state = state.lock().unwrap();
            let previous = std::mem::replace(&mut state.poke, Deferred::new());
            previous.settle(());
        }
    }

    fn watch_local_settlement(&self, activation: Arc<Activation>) {
        let manager = self.this();
        tokio::spawn(async move {
            let agent = activation.agent().expect("local activation");
            loop {
                let observation = activation.poke().expect("local poke");
                agent.when_idle().await;
                if activation.closing().is_some() {
                    return;
                }
                let readiness = {
                    let (manager, activation, observation) = (manager.clone(), activation.clone(), observation.clone());
                    manager.clone().locks.run(&activation.child_id.clone(), async move {
                        manager.settlement_state(&activation, &observation)
                    })
                    .await
                };
                match readiness {
                    SettlementState::Closed => return,
                    SettlementState::Retry => continue,
                    SettlementState::Wait => {
                        observation.wait().await;
                        continue;
                    }
                    SettlementState::Ready => {}
                }
                let final_seq = agent.seq();
                manager.flush_final_state(&activation).await;
                let attempt = {
                    let (inner, activation, observation, agent) =
                        (manager.clone(), activation.clone(), observation.clone(), agent.clone());
                    manager
                        .locks
                        .run(&activation.child_id.clone(), async move {
                            let state = inner.settlement_state(&activation, &observation);
                            if state != SettlementState::Ready {
                                return Err(state);
                            }
                            if agent.seq() != final_seq {
                                return Err(SettlementState::Retry);
                            }
                            let slot: Arc<Mutex<Option<Deferred<Result<(), Failure>>>>> = Arc::default();
                            let task_slot = slot.clone();
                            let task_manager = inner.clone();
                            let task_activation = activation.clone();
                            let maintained = agent.run_maintenance(Box::new(move || {
                                *task_slot.lock().unwrap() = Some(task_manager.close(&task_activation, false));
                                Box::pin(async { Ok(()) })
                            }));
                            match maintained {
                                // A host that cannot lease maintenance never
                                // will: stop watching instead of spinning.
                                Err(error) if is_host_unavailable(&error) => {
                                    inner.report_unsettled(&activation, &error);
                                    Err(SettlementState::Closed)
                                }
                                // Another activity owns the idle phase.
                                Err(_) => Err(SettlementState::Retry),
                                Ok(run) => {
                                    let ran = run.await;
                                    let done = slot.lock().unwrap().clone();
                                    match (done, ran) {
                                        (Some(done), _) => Ok(done),
                                        // The lease ended before the close ran:
                                        // never close outside it.
                                        (None, Err(error)) if is_host_unavailable(&error) => {
                                            inner.report_unsettled(&activation, &error);
                                            Err(SettlementState::Closed)
                                        }
                                        (None, _) => Err(SettlementState::Retry),
                                    }
                                }
                            }
                        })
                        .await
                };
                match attempt {
                    Err(SettlementState::Closed) => return,
                    Err(_) => continue,
                    Ok(done) => {
                        if let Err(error) = done.wait().await {
                            manager.report_teardown_failure(&activation, &error);
                        }
                        return;
                    }
                }
            }
        });
    }

    /// A settlement the host cannot carry out (its maintenance lease is
    /// unavailable): reported once; the activation stays open.
    fn report_unsettled(&self, activation: &Activation, error: &Failure) {
        self.host.warn(&format!(
            "subagent \"{}\" cannot settle: {}",
            activation.child_id,
            failure_message(error)
        ));
    }

    fn report_teardown_failure(&self, activation: &Activation, error: &Failure) {
        self.host.warn(&format!(
            "subagent \"{}\" activation teardown failed: {}",
            activation.child_id,
            failure_message(error)
        ));
    }

    fn settlement_state(&self, activation: &Activation, observation: &Deferred<()>) -> SettlementState {
        if activation.closing().is_some() {
            return SettlementState::Closed;
        }
        if !activation.poke().is_some_and(|poke| poke.ptr_eq(observation)) {
            return SettlementState::Retry;
        }
        let failed = activation.local_state().is_some_and(|state| state.lock().unwrap().failure_at.is_some());
        if !failed && activation.agent().is_some_and(|agent| pending_input(&agent)) {
            return SettlementState::Wait;
        }
        SettlementState::Ready
    }

    async fn finish_disposal(&self, activation: &Arc<Activation>, stop: bool) -> Result<(), Failure> {
        self.wake(activation);
        let child_id = activation.child_id.clone();
        let mut failures: Vec<Failure> = Vec::new();
        let mut result = SubagentResult::new(Vec::new(), StopReason::Error);
        let mut result_failure: Option<Failure> = None;
        let mut external_disposal: Option<BoxFuture<'static, Result<(), Failure>>> = None;
        let child = activation.agent();
        let detail = |error: &Failure| if child.is_none() { failure_message(error) } else { error_chain(error) };
        let captured: Result<SubagentResult, Failure> = async {
            match &activation.kind {
                ActivationKind::External { run, controller } => {
                    if stop {
                        controller.abort();
                        let dispose = run.dispose.clone();
                        let disposal = Deferred::new();
                        let settle = disposal.clone();
                        tokio::spawn(async move {
                            settle.settle(dispose().await);
                        });
                        external_disposal = Some(disposal.wait());
                    }
                    run.result.wait().await
                }
                ActivationKind::Local { handle, .. } => {
                    if stop {
                        handle.agent.cancel(super::interim_host::CancelKind::Parent, false)?;
                        handle.agent.when_idle().await;
                        self.flush_final_state(activation).await;
                    }
                    capture_local_result(activation)
                }
            }
        }
        .await;
        match captured {
            Ok(captured) => result = captured,
            Err(error) => {
                failures.push(
                    SubagentError::new(
                        format!("subagent \"{child_id}\" activation teardown failed: {}", detail(&error)),
                        SubagentErrorCode::ActivationTeardownFailed,
                    )
                    .with_cause(error.clone())
                    .into(),
                );
                result_failure = Some(error);
            }
        }
        let disposed = match &activation.kind {
            ActivationKind::Local { handle, .. } => (handle.dispose)().await,
            ActivationKind::External { run, .. } => match external_disposal {
                Some(disposal) => disposal.await,
                None => (run.dispose)().await,
            },
        };
        if let Err(error) = disposed {
            failures.push(
                SubagentError::new(
                    format!("subagent \"{child_id}\" activation handle disposal failed: {}", detail(&error)),
                    SubagentErrorCode::ActivationTeardownFailed,
                )
                .with_cause(error)
                .into(),
            );
        }
        let failure: Option<Failure> = match failures.len() {
            0 => None,
            1 => failures.pop(),
            count => Some(
                SubagentError::new(
                    format!(
                        "subagent \"{child_id}\" activation teardown failed at {count} boundaries: {}",
                        failures.iter().map(|item| detail(item)).collect::<Vec<_>>().join("; ")
                    ),
                    SubagentErrorCode::ActivationTeardownFailed,
                )
                .into(),
            ),
        };
        if failure.is_some()
            && result.stop_reason == StopReason::Completed
            && child.as_ref().is_some_and(pending_input)
        {
            result.stop_reason = StopReason::Error;
        }
        self.remove_resident(activation);
        (activation.release_slot)();
        let terminal =
            if failure.is_none() { result.clone() } else { SubagentResult::new(Vec::new(), StopReason::Error) };
        self.notify_settlement(activation, &result);
        if !activation.maintenance {
            let mut info = self.run_info(activation);
            info["stopReason"] = terminal.stop_reason.as_str().into();
            if !terminal.output.is_empty() {
                info["lastAssistantMessage"] = Value::Array(terminal.output.clone());
            }
            self.host.emit_lifecycle(LifecycleEvent::End(info), &activation.root);
        }
        match result_failure {
            None => activation.result.settle(Ok(result)),
            Some(error) => activation.result.settle(Err(error)),
        }
        match failure {
            None => Ok(()),
            Some(failure) => Err(failure),
        }
    }

    fn notify_settlement(&self, activation: &Activation, terminal: &SubagentResult) {
        if !*activation.accepted.lock().unwrap() || activation.delivery == Delivery::Caller {
            return;
        }
        let delivered: Result<(), Failure> = (|| {
            let parent_id = activation.ancestors.last().cloned().unwrap_or_default();
            let Some(parent) = self.host.agent(&parent_id) else { return Ok(()) };
            if !parent.is_active() || !self.root_of(&parent).is_ok_and(|root| same_agent(&root, &activation.root)) {
                return Ok(());
            }
            let omit = activation.local_state().is_some_and(|state| state.lock().unwrap().omit_closing_text);
            let message = create_settlement_message(
                &activation.child_id,
                &agent_address(activation.path.as_deref(), &activation.child_id),
                terminal,
                activation.is_local(),
                activation.is_local() && omit,
            );
            if self.closing_teardown_for(&parent)?.is_some() {
                return parent.inject(message);
            }
            let steer = !parent.is_idle();
            self.send_waking(&parent, message, steer)
        })();
        if let Err(error) = delivered {
            self.host.warn(&format!(
                "subagent \"{}\" settlement notice was not delivered to its parent: {}",
                activation.child_id,
                error_chain(&error)
            ));
        }
    }

    async fn flush_final_state(&self, activation: &Activation) {
        let Some(agent) = activation.agent() else { return };
        if let Err(error) = agent.flush().await {
            self.host.warn(&format!(
                "subagent \"{}\" best-effort final session flush failed; the persisted state may be unavailable or stale on resume: {}",
                activation.child_id,
                error_chain(&error)
            ));
        }
    }

    fn receipt(&self, activation: &Arc<Activation>) -> ActivationReceipt {
        let manager = self.this();
        let target = activation.clone();
        ActivationReceipt {
            child_id: activation.child_id.clone(),
            name: agent_address(activation.path.as_deref(), &activation.child_id),
            message_id: None,
            result: activation.result.clone(),
            dispose: Arc::new(move || manager.dispose(&target).wait()),
        }
    }

    async fn deliver_to_member(
        &self,
        root: &AgentRc,
        child_id: &str,
        content: Vec<Value>,
        options: DeliveryOptions,
    ) -> Result<String, Failure> {
        loop {
            self.assert_admitting(root)?;
            throw_if_aborted(&options.signal)?;
            let manager = self.this();
            let (root_inner, child, content_inner, options_inner) =
                (root.clone(), child_id.to_owned(), content.clone(), options.clone());
            let result: Result<Result<String, Deferred<Result<(), Failure>>>, Failure> = self
                .locks
                .run(child_id, async move {
                    let (root, options, content) = (root_inner, options_inner, content_inner);
                    if child == root.id() {
                        if content_has_image(&content) {
                            manager.assert_image_capable(&root, &options.signal).await?;
                        }
                        throw_if_aborted(&options.signal)?;
                        if let Some(authorize) = &options.authorize {
                            authorize()?;
                        }
                        manager.assert_admitting(&root)?;
                        let message = create_user_message(content, options.source.clone());
                        let id = message["id"].as_str().unwrap_or_default().to_owned();
                        manager.send_waking(&root, message, options.steer)?;
                        if let Some(accepted) = &options.on_accepted {
                            accepted();
                        }
                        return Ok(Ok(id));
                    }
                    let Some(activation) = manager.resident(&child) else {
                        let restored = manager.restore_target(&root, &child, &options.signal, None).await?;
                        return Ok(Ok(manager.submit_materialized(&restored, content, options, &root, None).await?));
                    };
                    if !same_agent(&activation.root, &root) {
                        return Err(SubagentError::new(
                            "target belongs to another subagent tree",
                            SubagentErrorCode::Unauthorized,
                        )
                        .into());
                    }
                    let agent = activation.require_local()?;
                    if activation.closing().is_none() && content_has_image(&content) {
                        manager.assert_image_capable(&agent, &options.signal).await?;
                    }
                    if let Some(closing) = activation.closing() {
                        return Ok(Err(closing));
                    }
                    Ok(Ok(manager.submit_admitted(&activation, content, &options, &root)?))
                })
                .await;
            match result? {
                Ok(message_id) => return Ok(message_id),
                Err(closing) => {
                    let _ = closing.wait().await;
                }
            }
        }
    }

    async fn observe_continuation(&self, child_id: &str, signal: &Signal) -> Result<Observation, Failure> {
        self.require_session_query()?;
        match self.host.observe_session(child_id, signal.clone()).await {
            Ok(observation) => Ok(observation),
            Err(error) => {
                throw_if_aborted(signal)?;
                Err(SubagentError::new(format!("subagent \"{child_id}\" is unavailable"), SubagentErrorCode::NotResumable)
                    .with_cause(Failure::Other(error.message))
                    .into())
            }
        }
    }

    async fn restore_target(
        &self,
        root: &AgentRc,
        child_id: &str,
        signal: &Signal,
        maintenance_selection: Option<ModelSelection>,
    ) -> Result<Arc<Activation>, Failure> {
        let manager = self.this();
        let (root_inner, child) = (root.clone(), child_id.to_owned());
        self.track_startup(root, signal, move |signal| {
            Box::pin(async move { manager.restore_target_body(root_inner, child, signal, maintenance_selection).await })
        })
        .await
    }

    async fn restore_target_body(
        self: Arc<Self>,
        root: AgentRc,
        child_id: String,
        signal: Signal,
        maintenance_selection: Option<ModelSelection>,
    ) -> Result<Arc<Activation>, Failure> {
        let source = self.observe_continuation(&child_id, &signal).await?;
        self.assert_admitting(&root)?;
        let own: Vec<Value> = source
            .events
            .iter()
            .skip(source.inherited_event_count as usize)
            .map(|event| (**event).clone())
            .collect();
        let descriptor = fold_subagent_descriptor(&own).map_err(|error| {
            Failure::from(
                SubagentError::new(
                    format!(
                        "subagent \"{child_id}\" has a corrupt continuation descriptor and cannot be resumed; choose a different target"
                    ),
                    SubagentErrorCode::NotResumable,
                )
                .with_cause(Failure::Other(error)),
            )
        })?;
        let Some(Descriptor::Continuable(descriptor)) = descriptor else {
            return Err(SubagentError::new(
                format!(
                    "subagent \"{child_id}\" has no supported continuation state and cannot be resumed; choose a different target"
                ),
                SubagentErrorCode::NotResumable,
            )
            .into());
        };
        let (_, ancestors, path) = self.resolve_creation_ancestry(&source, &signal, Some(&root)).await?;
        let values = source.projections.as_ref();
        if maintenance_selection.is_some() {
            if let Some(pending) = values.and_then(|values| values.get("inbox")) {
                let count = pending["next-turn"].as_array().map_or(0, Vec::len)
                    + pending["next-step"].as_array().map_or(0, Vec::len);
                if count > 0 {
                    return Err(SubagentError::new(
                        format!("subagent \"{child_id}\" has pending input; continue it before changing its model"),
                        SubagentErrorCode::ContinuationUnavailable,
                    )
                    .into());
                }
            }
        }
        let recorded = values
            .and_then(|values| values.get("modelSelection"))
            .and_then(|selection| selection.get("next"))
            .and_then(model_selection_of);
        let agent_options =
            restoration_options(&descriptor, recorded.as_ref(), maintenance_selection.as_ref())?;
        let restored: Result<Arc<Activation>, Failure> = async {
            let projected = values.and_then(|values| values.get("agentPreset")).cloned();
            if projected.is_none() && source.events.iter().any(|event| event["type"] == "agent-preset/selected") {
                return Err(SubagentError::new(
                    format!("subagent \"{child_id}\" has no agent preset projection for restoration"),
                    SubagentErrorCode::NotResumable,
                )
                .into());
            }
            let agent_preset = match projected {
                Some(preset) => preset.as_str().map(str::to_owned),
                None => source.header["agentPreset"].as_str().map(str::to_owned),
            };
            self.materialize(MaterializeInputs {
                provider: descriptor.provider.clone(),
                root: root.clone(),
                ancestors,
                path,
                signal: signal.clone(),
                delivery: Delivery::Parent,
                kind: MaterializeKind::Local {
                    child_id: child_id.clone(),
                    create: None,
                    agent_options,
                    composition: ChildComposition {
                        agent_preset,
                        persona: descriptor.persona.clone(),
                        tool_filter: descriptor.tool_filter.clone(),
                    },
                    output_schema: None,
                    maintenance: maintenance_selection.is_some(),
                },
            })
            .await
        }
        .await;
        restored.map_err(|error| {
            if super::activation::aborted(&signal) {
                return Failure::Aborted;
            }
            if matches!(error, Failure::Subagent(_)) {
                return error;
            }
            SubagentError::new(format!("subagent \"{child_id}\" is unavailable"), SubagentErrorCode::NotResumable)
                .with_cause(error)
                .into()
        })
    }

    async fn submit_materialized(
        &self,
        activation: &Arc<Activation>,
        content: Vec<Value>,
        options: DeliveryOptions,
        parent: &AgentRc,
        commit: Option<Box<dyn FnOnce() -> Result<(), Failure> + Send>>,
    ) -> Result<String, Failure> {
        let outcome: Result<String, Failure> = async {
            if content_has_image(&content) {
                self.assert_image_capable(&activation.require_local()?, &options.signal).await?;
                if activation.closing().is_some() {
                    return Err(SubagentError::new(
                        format!("subagent \"{}\" is closing", activation.child_id),
                        SubagentErrorCode::ActivationClosing,
                    )
                    .into());
                }
            }
            let message_id = self.submit_admitted(activation, content, &options, parent)?;
            if let Some(commit) = commit {
                commit()?;
            }
            self.accept(activation);
            Ok(message_id)
        }
        .await;
        if outcome.is_err() {
            if let Err(cleanup) = self.dispose(activation).wait().await {
                self.host.warn(&format!(
                    "subagent continuation: disposal after admission or catalog append failure also failed: Error: {}",
                    failure_message(&cleanup)
                ));
            }
        }
        outcome
    }

    fn submit_admitted(
        &self,
        activation: &Arc<Activation>,
        content: Vec<Value>,
        options: &DeliveryOptions,
        parent: &AgentRc,
    ) -> Result<String, Failure> {
        let message = create_user_message(content, options.source.clone());
        let id = message["id"].as_str().unwrap_or_default().to_owned();
        throw_if_aborted(&options.signal)?;
        if let Some(authorize) = &options.authorize {
            authorize()?;
        }
        self.assert_admitting(parent)?;
        let delivered = self.deliver(activation, message, options.steer);
        self.wake(activation);
        delivered?;
        if let Some(accepted) = &options.on_accepted {
            accepted();
        }
        Ok(id)
    }

    async fn assert_image_capable(&self, agent: &AgentRc, signal: &Signal) -> Result<(), Failure> {
        let Some(selection) = agent.model_current()? else { return Ok(()) };
        if !self.host.has_llm() {
            return Ok(());
        }
        let info = self.host.resolve_model_info(&selection.provider, &selection.model, signal.clone()).await?;
        if info.input_modalities.is_some_and(|modalities| !modalities.iter().any(|modality| modality == "image")) {
            return Err(SubagentError::new(
                format!("Model \"{}\" does not support image input.", selection.model),
                SubagentErrorCode::ModelDoesNotSupportImages,
            )
            .into());
        }
        Ok(())
    }

    fn require_persistence(&self) -> Result<(), Failure> {
        if !self.host.has_persistence() {
            return Err(SubagentError::new(
                "continuable subagents require session persistence (load a dsh-session-persistence backend)",
                SubagentErrorCode::PersistenceUnavailable,
            )
            .into());
        }
        Ok(())
    }

    fn require_session_query(&self) -> Result<(), Failure> {
        if !self.host.has_session_query() {
            return Err(SubagentError::new(
                "continuable subagents require session query (load @deepseek-ai/dsh-session-query)",
                SubagentErrorCode::ContinuationUnavailable,
            )
            .into());
        }
        Ok(())
    }
}

fn descriptor_label(descriptor: &Descriptor) -> String {
    match descriptor {
        Descriptor::Continuable(continuable) => continuable.label.clone(),
        Descriptor::OneShot { label, .. } => label.clone().unwrap_or_default(),
    }
}

fn model_selection_of(value: &Value) -> Option<ModelSelection> {
    Some(ModelSelection {
        provider: value.get("provider")?.as_str()?.to_owned(),
        model: value.get("model")?.as_str()?.to_owned(),
        reasoning_effort: value.get("reasoningEffort").and_then(Value::as_str).map(str::to_owned),
    })
}

