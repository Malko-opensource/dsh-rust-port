//! Plugin fibers: pending until their injections resolve, active while they
//! hold, and unloaded in reverse effect order (vendor/cordis/src/fiber.ts).
use super::context::{Context, Root};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

/// Services a plugin requires before it applies, and those it reads if present.
#[derive(Clone, Debug, Default)]
pub struct Inject {
    pub required: Vec<String>,
    pub optional: Vec<String>,
}

impl Inject {
    pub fn required(names: &[&str]) -> Self {
        Self {
            required: names.iter().map(|name| (*name).to_owned()).collect(),
            optional: Vec::new(),
        }
    }
}

/// A plugin runtime: a package's `apply(ctx, config)` with its injections.
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn inject(&self) -> Inject {
        Inject::default()
    }
    /// Register the plugin's services, listeners and effects on `ctx`.
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FiberState {
    Pending,
    Loading,
    Active,
    Failed,
    Unloading,
    Disposed,
}

type Disposer = Box<dyn FnOnce() + Send>;

pub struct Fiber {
    pub id: u64,
    pub entry_id: Option<String>,
    parent: Option<Weak<Fiber>>,
    plugin: Option<Arc<dyn Plugin>>,
    raw_config: Value,
    pub(super) inject: Inject,
    pub(super) isolate: BTreeMap<String, String>,
    pub(super) base_url: Option<String>,
    state: Mutex<FiberState>,
    error: Mutex<Option<String>>,
    config: Mutex<Option<Value>>,
    effects: Mutex<Vec<(u64, Disposer)>>,
}

impl Fiber {
    pub(super) fn root() -> Arc<Self> {
        Arc::new(Self {
            id: 0,
            entry_id: None,
            parent: None,
            plugin: None,
            raw_config: Value::Null,
            inject: Inject::default(),
            isolate: BTreeMap::new(),
            base_url: None,
            state: Mutex::new(FiberState::Active),
            error: Mutex::default(),
            config: Mutex::default(),
            effects: Mutex::default(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn child(
        id: u64,
        parent: &Arc<Fiber>,
        plugin: Arc<dyn Plugin>,
        raw_config: Value,
        inject: Inject,
        isolate: BTreeMap<String, String>,
        base_url: Option<String>,
        entry_id: Option<String>,
    ) -> Arc<Self> {
        Arc::new(Self {
            id,
            entry_id,
            parent: Some(Arc::downgrade(parent)),
            plugin: Some(plugin),
            raw_config,
            inject,
            isolate,
            base_url,
            state: Mutex::new(FiberState::Pending),
            error: Mutex::default(),
            config: Mutex::default(),
            effects: Mutex::default(),
        })
    }

    pub fn name(&self) -> &str {
        self.plugin.as_ref().map_or("root", |plugin| plugin.name())
    }

    /// `<entry id> (<plugin name>)`, for diagnostics.
    pub fn label(&self) -> String {
        match &self.entry_id {
            Some(id) => format!("{id} ({})", self.name()),
            None => self.name().to_owned(),
        }
    }

    pub fn state(&self) -> FiberState {
        *self.state.lock().unwrap()
    }

    pub fn error(&self) -> Option<String> {
        self.error.lock().unwrap().clone()
    }

    /// The configuration resolved at the last activation.
    pub fn config(&self) -> Option<Value> {
        self.config.lock().unwrap().clone()
    }

    pub(super) fn assert_active(&self) -> Result<(), String> {
        match self.state() {
            FiberState::Active | FiberState::Loading => Ok(()),
            _ => Err(format!("cannot create effect on inactive context ({})", self.label())),
        }
    }

    pub(super) fn push_effect(&self, id: u64, dispose: Disposer) {
        self.effects.lock().unwrap().push((id, dispose));
    }

    pub(super) fn take_effect(&self, id: u64) -> Option<Disposer> {
        let mut effects = self.effects.lock().unwrap();
        let index = effects.iter().position(|(effect, _)| *effect == id)?;
        Some(effects.remove(index).1)
    }

    fn parent_active(&self) -> bool {
        match &self.parent {
            None => true,
            Some(parent) => parent
                .upgrade()
                .is_some_and(|parent| matches!(parent.state(), FiberState::Active | FiberState::Loading)),
        }
    }

    /// Activate a pending fiber whose injections resolved; unload an active one that lost one.
    pub(super) fn check(self: &Arc<Self>, root: &Arc<Root>) {
        let ctx = Context { root: root.clone(), fiber: self.clone() };
        let satisfied = self.parent_active() && self.inject.required.iter().all(|name| ctx.has(name));
        match self.state() {
            FiberState::Pending if satisfied => self.activate(&ctx),
            FiberState::Active if !satisfied => {
                self.unload();
                *self.state.lock().unwrap() = FiberState::Pending;
            }
            _ => {}
        }
    }

    fn activate(self: &Arc<Self>, ctx: &Context) {
        let Some(plugin) = self.plugin.clone() else { return };
        *self.state.lock().unwrap() = FiberState::Loading;
        let result = super::expr::resolve_tree(&self.raw_config, ctx)
            .map_err(|error| format!("configuration expression failed: {error}"))
            .and_then(|config| {
                *self.config.lock().unwrap() = Some(config.clone());
                plugin.apply(ctx, config)
            });
        match result {
            Ok(()) => *self.state.lock().unwrap() = FiberState::Active,
            Err(error) => {
                ctx.warn(format!("activation failed: {error}"));
                *self.error.lock().unwrap() = Some(error);
                self.unload();
                *self.state.lock().unwrap() = FiberState::Failed;
            }
        }
    }

    /// Run every effect disposer, newest first.
    fn unload(&self) {
        *self.state.lock().unwrap() = FiberState::Unloading;
        loop {
            let next = self.effects.lock().unwrap().pop();
            let Some((_, dispose)) = next else { break };
            dispose();
        }
    }

    /// Unload and remove the fiber from its root.
    pub(super) fn dispose(self: &Arc<Self>, root: &Arc<Root>) {
        if matches!(self.state(), FiberState::Disposed) {
            return;
        }
        self.unload();
        *self.state.lock().unwrap() = FiberState::Disposed;
        root.fibers.lock().unwrap().retain(|fiber| !Arc::ptr_eq(fiber, self));
    }
}
