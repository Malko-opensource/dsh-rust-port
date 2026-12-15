//! Filesystem observation policy for tool executions. Owner identity lives for
//! exactly as long as its session. A plugin mount has a separate table.
use crate::patch_tool::{FsCode, FsIssue, SourceIntent, Target, Version, WriteIntent};
use crate::wire::WireText;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsObservation as Observation;
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, Weak},
};

#[path = "fs_observation_contract.rs"]
mod contract;
pub(crate) use contract::write_guard;
pub use contract::{LISTENERS, PLUGIN_NAME, TEARDOWN_LABEL};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

#[derive(Default)]
struct Owner {
    gates: Mutex<Vec<Weak<Gate>>>,
}

impl Drop for Owner {
    fn drop(&mut self) {
        let id = self as *const Self as usize;
        for gate in lock(&self.gates).iter().filter_map(Weak::upgrade) {
            lock(&gate.files).remove(&id);
        }
    }
}

/// Clone the same handle when several executions refer to one session object.
#[derive(Clone, Default)]
pub struct SessionOwner(Arc<Owner>);

#[derive(Clone, Copy, Default)]
pub struct Agent<'a> {
    pub session: Option<&'a SessionOwner>,
}

#[derive(Clone, Copy, Default)]
pub struct Actor<'a> {
    pub agent: Option<Agent<'a>>,
}

fn owner(actor: Option<Actor<'_>>) -> Option<&SessionOwner> {
    actor?.agent?.session
}

type Observations = HashMap<WireText, Option<Version>>;

#[derive(Default)]
struct Gate {
    files: Mutex<HashMap<usize, Observations>>,
}

impl Gate {
    // The outer option distinguishes unseen from a recorded absence.
    fn prior(&self, target: &Target, actor: Option<Actor<'_>>) -> Option<Option<Version>> {
        let id = Arc::as_ptr(&owner(actor)?.0) as usize;
        lock(&self.files)
            .get(&id)?
            .get(target.f_targetKey.value())
            .cloned()
    }

    fn observe(
        self: &Arc<Self>,
        target: &Target,
        observation: &Observation,
        actor: Option<Actor<'_>>,
    ) {
        let Some(owner) = owner(actor) else { return };
        let id = Arc::as_ptr(&owner.0) as usize;
        let mut gates = lock(&owner.0.gates);
        let mut files = lock(&self.files);
        let targets = files.entry(id).or_insert_with(|| {
            gates.retain(|g| g.strong_count() != 0);
            if !gates
                .iter()
                .any(|g| std::ptr::eq(g.as_ptr(), Arc::as_ptr(self)))
            {
                gates.push(Arc::downgrade(self));
            }
            HashMap::new()
        });
        let version = contract::observed_version(observation).cloned();
        targets.insert(target.f_targetKey.value().clone(), version);
    }

    fn write_intent(&self, target: &Target, actor: Option<Actor<'_>>) -> WriteIntent {
        match self.prior(target, actor) {
            Some(Some(version)) => WriteIntent::from_replaceIfVersion(version),
            _ => WriteIntent::from_createIfAbsent(),
        }
    }

    fn require_present(
        &self,
        verb: &str,
        target: &Target,
        actor: Option<Actor<'_>>,
    ) -> Result<Version, FsIssue> {
        match self.prior(target, actor) {
            None => Err(contract::unseen(verb, &target.f_displayPath)),
            Some(None) => Err(contract::absent(verb, &target.f_displayPath)),
            Some(Some(version)) => Ok(version),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenerKind {
    Write,
    Edit,
    Delete,
    Observed,
}

pub type Decision<'a, T> = Pin<Box<dyn Future<Output = Result<Option<T>, FsIssue>> + Send + 'a>>;
pub type Decider<T> =
    Arc<dyn for<'a> Fn(&'a Target, Option<Actor<'a>>) -> Decision<'a, T> + Send + Sync>;
pub type Observer = Arc<dyn Fn(&Target, &Observation, Option<Actor<'_>>) + Send + Sync>;

#[derive(Clone)]
pub enum Listener {
    Write(Decider<WriteIntent>),
    Source(Decider<Version>),
    Observed(Observer),
}

/// The runtime can install the listeners in its own ordered waterfall and
/// synchronous event emitter, with cleanup attached to the owning plugin.
pub trait Registrar {
    fn effect(&mut self, label: &'static str, dispose: Box<dyn FnOnce() + Send + Sync>);
    fn on(&mut self, event: &'static str, handler: Listener);
}

pub fn apply(ctx: &mut impl Registrar) {
    let gate = Arc::new(Gate::default());
    let cleanup = Arc::clone(&gate);
    ctx.effect(
        TEARDOWN_LABEL,
        Box::new(move || lock(&cleanup.files).clear()),
    );
    for &(event, kind) in LISTENERS {
        let gate = Arc::clone(&gate);
        let listener = match kind {
            ListenerKind::Write => Listener::Write(Arc::new(move |target, actor| {
                let gate = Arc::clone(&gate);
                Box::pin(async move { Ok(Some(gate.write_intent(target, actor))) })
            })),
            ListenerKind::Edit | ListenerKind::Delete => {
                let verb = if kind == ListenerKind::Edit {
                    "edit"
                } else {
                    "delete"
                };
                Listener::Source(Arc::new(move |target, actor| {
                    let gate = Arc::clone(&gate);
                    Box::pin(async move { gate.require_present(verb, target, actor).map(Some) })
                }))
            }
            ListenerKind::Observed => {
                Listener::Observed(Arc::new(move |target, observation, actor| {
                    gate.observe(target, observation, actor);
                }))
            }
        };
        ctx.on(event, listener);
    }
}

#[derive(Default)]
pub struct Scope {
    hooks: Vec<(&'static str, Listener)>,
    cleanups: Vec<Box<dyn FnOnce() + Send + Sync>>,
}

impl Registrar for Scope {
    fn effect(&mut self, _label: &'static str, dispose: Box<dyn FnOnce() + Send + Sync>) {
        self.cleanups.push(dispose);
    }
    fn on(&mut self, event: &'static str, handler: Listener) {
        self.hooks.push((event, handler));
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        for cleanup in self.cleanups.drain(..).rev() {
            cleanup();
        }
    }
}

/// Keep this handle with the plugin. Dropping it detaches its listeners.
#[must_use]
pub struct Mount {
    _scope: Arc<Scope>,
}

#[derive(Default)]
pub struct ObservationEvents {
    scopes: Mutex<Vec<Weak<Scope>>>,
}

impl ObservationEvents {
    pub fn register(&self, setup: impl FnOnce(&mut Scope)) -> Mount {
        let mut scope = Scope::default();
        setup(&mut scope);
        let scope = Arc::new(scope);
        let mut scopes = lock(&self.scopes);
        scopes.retain(|s| s.strong_count() != 0);
        scopes.push(Arc::downgrade(&scope));
        Mount { _scope: scope }
    }

    pub fn mount(&self) -> Mount {
        self.register(apply)
    }

    fn listeners(&self, name: &str) -> Vec<Listener> {
        // Take a snapshot before invoking user code or disposal callbacks.
        let scopes: Vec<_> = lock(&self.scopes)
            .iter()
            .filter_map(Weak::upgrade)
            .collect();
        scopes
            .iter()
            .flat_map(|s| &s.hooks)
            .filter_map(|(event, handler)| (*event == name).then(|| handler.clone()))
            .collect()
    }
}

#[derive(Clone, Copy)]
pub struct Binding<'a> {
    pub events: &'a ObservationEvents,
    pub actor: Option<Actor<'a>>,
}
impl Binding<'_> {
    pub fn write_intent<'a>(&'a self, target: &'a Target) -> Decision<'a, WriteIntent> {
        for hook in self.events.listeners("fs/write-intent") {
            if let Listener::Write(decide) = hook {
                return decide(target, self.actor);
            }
        }
        Box::pin(async { Ok(None) })
    }
    pub fn source_intent<'a>(
        &'a self,
        target: &'a Target,
        kind: SourceIntent,
    ) -> Decision<'a, Version> {
        let event = match kind {
            SourceIntent::Edit => "fs/edit-intent",
            SourceIntent::Delete => "fs/delete-intent",
        };
        for hook in self.events.listeners(event) {
            if let Listener::Source(decide) = hook {
                return decide(target, self.actor);
            }
        }
        Box::pin(async { Ok(None) })
    }
    pub fn observed(&self, target: &Target, observation: &Observation) {
        for hook in self.events.listeners("fs/observed") {
            if let Listener::Observed(observer) = hook {
                observer(target, observation, self.actor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dropping_the_last_owner_releases_all_gates_immediately() {
        let owner = SessionOwner::default();
        let shared = owner.clone();
        let gates = [Arc::new(Gate::default()), Arc::new(Gate::default())];
        let target = Target {
            f_displayPath: "file".into(),
            f_targetKey: WireText::from("key").into(),
        };
        let a = Some(Actor {
            agent: Some(Agent {
                session: Some(&owner),
            }),
        });
        for gate in &gates {
            gate.observe(
                &target,
                &Observation::from_present(Version::new("v".into())),
                a,
            );
        }
        drop(owner);
        for gate in &gates {
            assert_eq!(lock(&gate.files).len(), 1);
        }
        drop(shared);
        for gate in &gates {
            assert!(lock(&gate.files).is_empty());
        }
    }
}
