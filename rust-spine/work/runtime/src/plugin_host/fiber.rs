//! Plugin fibers: pending until their injections resolve, active while they
//! hold, and unloaded in reverse effect order (vendor/cordis/src/fiber.ts).
//!
//! A fiber binds the implementations of its injections when it activates and
//! keeps reading them until its cleanup has run, even after the provider
//! withdrew them; a changed implementation restarts it. Disposers may be
//! asynchronous: their futures are joined by [`Root::settle`].
use super::context::{AnyValue, Context, Root, ServiceBridge};
use super::BoxFuture;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::panic::{catch_unwind, AssertUnwindSafe};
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
    /// Object-key paths of config values the running plugin takes in place
    /// (a schemastery `.volatile()` field at a fixed path, ask 56); an empty
    /// path is the whole config. A config change confined to them keeps the
    /// fiber and emits [`super::events::LoaderVolatileUpdate`] instead of a
    /// restart.
    fn volatile_paths(&self) -> Vec<Vec<String>> {
        Vec::new()
    }
}

/// What [`Fiber::update_config`] did with a new raw config.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigUpdate {
    /// The fiber keeps running (its volatile values committed, or the
    /// candidate was rejected and logged).
    Kept,
    /// An ordinary value changed (or the fiber is not active): restart it.
    Restart,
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

pub(super) enum Disposer {
    Sync(Box<dyn FnOnce() + Send>),
    Async(Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>),
}

/// The implementation of one injection, as bound at activation.
#[derive(Clone)]
pub(super) struct Bound {
    pub id: u64,
    pub value: Arc<AnyValue>,
    pub bridge: Option<Arc<dyn ServiceBridge>>,
    /// The providing fiber.
    pub owner: Weak<Fiber>,
}

impl Bound {
    /// Cordis strict `get` (reflect.ts `_getImpl`): a service whose provider
    /// is unloading, failed or disposed is not served, even while its
    /// provision effect still waits behind an asynchronous disposer.
    pub(super) fn live(&self) -> bool {
        self.owner.upgrade().is_some_and(|fiber| {
            matches!(fiber.state(), FiberState::Active | FiberState::Loading)
                && !fiber.deferring.load(std::sync::atomic::Ordering::SeqCst)
        })
    }
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".into())
}

pub struct Fiber {
    pub id: u64,
    pub entry_id: Option<String>,
    parent: Option<Weak<Fiber>>,
    plugin: Option<Arc<dyn Plugin>>,
    raw_config: Mutex<Value>,
    pub(super) inject: Inject,
    pub(super) isolate: BTreeMap<String, String>,
    pub(super) base_url: Option<String>,
    /// Event receiver of this subtree (an agent id), for receiver filtering.
    pub(super) receiver: Option<Arc<str>>,
    /// Injection implementations held since activation.
    pub(super) bound: Mutex<HashMap<String, Bound>>,
    state: Mutex<FiberState>,
    error: Mutex<Option<String>>,
    config: Mutex<Option<Value>>,
    effects: Mutex<Vec<(u64, Disposer)>>,
    /// Activation work deferred by `apply` (ask 23): the fiber stays
    /// `Loading`, and its services stay unserved, until it settles.
    deferred: Mutex<Vec<BoxFuture<'static, Result<(), String>>>>,
    pub(super) deferring: std::sync::atomic::AtomicBool,
    /// Wakes a deferred activation when the fiber unloads first.
    abandon: tokio::sync::Notify,
}

impl Fiber {
    pub(super) fn root() -> Arc<Self> {
        Arc::new(Self {
            id: 0,
            entry_id: None,
            parent: None,
            plugin: None,
            raw_config: Mutex::new(Value::Null),
            inject: Inject::default(),
            isolate: BTreeMap::new(),
            base_url: None,
            receiver: None,
            bound: Mutex::default(),
            state: Mutex::new(FiberState::Active),
            error: Mutex::default(),
            config: Mutex::default(),
            effects: Mutex::default(),
            deferred: Mutex::default(),
            deferring: Default::default(),
            abandon: tokio::sync::Notify::new(),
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
        receiver: Option<Arc<str>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            id,
            entry_id,
            parent: Some(Arc::downgrade(parent)),
            plugin: Some(plugin),
            raw_config: Mutex::new(raw_config),
            inject,
            isolate,
            base_url,
            receiver,
            bound: Mutex::default(),
            state: Mutex::new(FiberState::Pending),
            error: Mutex::default(),
            config: Mutex::default(),
            effects: Mutex::default(),
            deferred: Mutex::default(),
            deferring: Default::default(),
            abandon: tokio::sync::Notify::new(),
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

    /// The configuration resolved at the last activation (or the last
    /// volatile update).
    pub fn config(&self) -> Option<Value> {
        self.config.lock().unwrap().clone()
    }

    /// The raw configuration (before expressions), as last given.
    pub fn raw_config(&self) -> Value {
        self.raw_config.lock().unwrap().clone()
    }

    /// The plugin's volatile config paths ([`Plugin::volatile_paths`]).
    pub fn volatile_paths(&self) -> Vec<Vec<String>> {
        self.plugin.as_ref().map_or_else(Vec::new, |plugin| plugin.volatile_paths())
    }

    /// Cordis `Entry.update` for a change of the entry's config only (ask
    /// 56, vendor/loader config/entry.ts:159-208). An active fiber whose
    /// raw configs differ only in volatile values keeps running: the raw
    /// config is replaced, the candidate is resolved and checked by the
    /// fiber's own `internal/config` validators (a failure is logged and the
    /// running values stay), and when the resolved ordinary values are
    /// unchanged the new config is committed and the fiber's own
    /// `loader/volatile-update` listeners hear the changed paths. Otherwise
    /// [`ConfigUpdate::Restart`]. `ctx` is any context of the same root.
    pub fn update_config(self: &Arc<Self>, ctx: &Context, raw: Value) -> ConfigUpdate {
        crate::debug_assert_host_thread!();
        let paths = self.volatile_paths();
        if self.state() != FiberState::Active
            || paths.is_empty()
            || !equal_except_volatile(&self.raw_config(), &raw, &paths)
        {
            return ConfigUpdate::Restart;
        }
        *self.raw_config.lock().unwrap() = raw.clone();
        let own = ctx.for_fiber(self.clone());
        let candidate = super::expr::resolve_tree(&raw, &own)
            .map_err(|error| format!("configuration expression failed: {error}"))
            .and_then(|candidate| {
                for validate in own.listeners_owned::<super::events::InternalConfig>(self.id) {
                    catch_unwind(AssertUnwindSafe(|| validate(&candidate)))
                        .unwrap_or_else(|panic| Err(panic_text(&*panic)))?;
                }
                Ok(candidate)
            });
        let candidate = match candidate {
            Ok(candidate) => candidate,
            Err(error) => {
                own.warn(format!("volatile config update failed: {error}"));
                return ConfigUpdate::Kept;
            }
        };
        let current = self.config().unwrap_or(Value::Null);
        if !equal_except_volatile(&current, &candidate, &paths) {
            return ConfigUpdate::Restart;
        }
        let changed: Vec<Vec<String>> = paths
            .into_iter()
            .filter(|path| value_at(&current, path) != value_at(&candidate, path))
            .collect();
        if changed.is_empty() {
            return ConfigUpdate::Kept;
        }
        *self.config.lock().unwrap() = Some(candidate.clone());
        for listener in own.listeners_owned::<super::events::LoaderVolatileUpdate>(self.id) {
            // Every value is committed: a listener failure does not fail the update.
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| listener(&changed, &candidate))) {
                own.warn(format!("loader/volatile-update listener panicked: {}", panic_text(&*panic)));
            }
        }
        ConfigUpdate::Kept
    }

    pub(super) fn assert_active(&self) -> Result<(), String> {
        match self.state() {
            FiberState::Active | FiberState::Loading => Ok(()),
            _ => Err(format!(
                "cannot create effect on inactive context ({})",
                self.label()
            )),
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
            Some(parent) => parent.upgrade().is_some_and(|parent| {
                matches!(parent.state(), FiberState::Active | FiberState::Loading)
            }),
        }
    }

    fn injections(&self) -> impl Iterator<Item = &String> {
        self.inject
            .required
            .iter()
            .chain(self.inject.optional.iter())
    }

    /// Whether a live implementation differs from the one bound.
    fn rebound(&self, root: &Root, ctx: &Context) -> bool {
        let bound = self.bound.lock().unwrap();
        self.injections().any(|name| {
            let live = root.find(name, &ctx.label(name)).map(|found| found.id);
            live != bound.get(name).map(|held| held.id)
        })
    }

    /// Activate a pending fiber whose injections resolved; restart an active
    /// one whose injections changed, or unload it when one is missing.
    pub(super) fn check(self: &Arc<Self>, root: &Arc<Root>) {
        let ctx = Context {
            root: root.clone(),
            fiber: self.clone(),
        };
        let satisfied = self.parent_active()
            && self
                .inject
                .required
                .iter()
                .all(|name| root.find(name, &ctx.label(name)).is_some());
        match self.state() {
            FiberState::Pending if satisfied => self.activate(&ctx),
            FiberState::Active if !satisfied || self.rebound(root, &ctx) => {
                self.unload(root);
                *self.state.lock().unwrap() = FiberState::Pending;
                self.check(root);
            }
            _ => {}
        }
    }

    fn activate(self: &Arc<Self>, ctx: &Context) {
        let Some(plugin) = self.plugin.clone() else {
            return;
        };
        *self.state.lock().unwrap() = FiberState::Loading;
        {
            let mut bound = self.bound.lock().unwrap();
            bound.clear();
            for name in self.injections() {
                if let Some(found) = ctx.root.find(name, &ctx.label(name)) {
                    bound.insert(name.clone(), found);
                }
            }
        }
        let raw_config = self.raw_config();
        let result = super::expr::resolve_tree(&raw_config, ctx)
            .map_err(|error| format!("configuration expression failed: {error}"))
            .and_then(|config| {
                *self.config.lock().unwrap() = Some(config.clone());
                catch_unwind(AssertUnwindSafe(|| plugin.apply(ctx, config)))
                    .unwrap_or_else(|panic| Err(format!("apply panicked: {}", panic_text(&*panic))))
            });
        let deferred: Vec<_> = std::mem::take(&mut *self.deferred.lock().unwrap());
        match result {
            Ok(()) if deferred.is_empty() => *self.state.lock().unwrap() = FiberState::Active,
            Ok(()) => {
                // Async activation (ask 23): stay `Loading` until the
                // deferred work resolves; a failure fails and unloads.
                use std::sync::atomic::Ordering;
                self.deferring.store(true, Ordering::SeqCst);
                let (fiber, owner) = (self.clone(), ctx.clone());
                let activation = async move {
                    let run = async {
                        for work in deferred {
                            work.await?;
                        }
                        Ok(())
                    };
                    // An unload abandons the activation (cordis drops the
                    // pending apply's outcome on a disposed fiber).
                    let outcome = tokio::select! {
                        outcome = run => outcome,
                        _ = fiber.abandon.notified() => Ok(()),
                    };
                    fiber.deferring.store(false, Ordering::SeqCst);
                    if fiber.state() != FiberState::Loading {
                        return;
                    }
                    match outcome {
                        Ok(()) => *fiber.state.lock().unwrap() = FiberState::Active,
                        Err(error) => {
                            owner.warn(format!("activation failed: {error}"));
                            *fiber.error.lock().unwrap() = Some(error);
                            fiber.unload(&owner.root);
                            *fiber.state.lock().unwrap() = FiberState::Failed;
                        }
                    }
                    owner.root.refresh();
                };
                ctx.root
                    .spawn_cleanup(self.ancestry(), Box::pin(activation));
            }
            Err(error) => {
                ctx.warn(format!("activation failed: {error}"));
                *self.error.lock().unwrap() = Some(error);
                self.unload(&ctx.root);
                *self.state.lock().unwrap() = FiberState::Failed;
            }
        }
    }

    /// Queue activation work (`Context::defer_activation`); only while
    /// this fiber's `apply` runs.
    pub(super) fn defer(&self, work: BoxFuture<'static, Result<(), String>>) -> Result<(), String> {
        if self.state() != FiberState::Loading {
            return Err("defer_activation is only available while the plugin applies".into());
        }
        self.deferred.lock().unwrap().push(work);
        Ok(())
    }

    /// Run every effect disposer, newest first; asynchronous ones are
    /// started here and joined by [`Root::settle`]. A panicking disposer is
    /// reported and the rest still run. Bindings are released afterwards.
    pub(super) fn unload(self: &Arc<Self>, root: &Arc<Root>) {
        if self.plugin.is_some() {
            *self.state.lock().unwrap() = FiberState::Unloading;
        }
        if self.deferring.load(std::sync::atomic::Ordering::SeqCst) {
            self.abandon.notify_one();
        }
        loop {
            let next = self.effects.lock().unwrap().pop();
            let Some((id, dispose)) = next else { break };
            if let Disposer::Async(first) = dispose {
                // Ask 34: cordis awaits each disposer before the next. The
                // disposer starts now, while the older effects (listeners,
                // hooks) are still registered, so its synchronous part can
                // still remove them; whatever remains is disposed after it
                // settles. Effects added later (a restart) are not touched.
                let label = self.label();
                let started = catch_unwind(AssertUnwindSafe(first));
                let (fiber, owner) = (self.clone(), root.clone());
                let chain = async move {
                    match started {
                        Ok(future) => {
                            if let Err(error) = crate::plugin_host::Invocation::spawn(future).await
                            {
                                eprintln!("dsh: [{label}] asynchronous disposer failed: {error}");
                            }
                        }
                        Err(panic) => eprintln!(
                            "dsh: [{label}] effect disposer panicked: {}",
                            panic_text(&*panic)
                        ),
                    }
                    loop {
                        let next = {
                            let mut effects = fiber.effects.lock().unwrap();
                            effects
                                .iter()
                                .rposition(|(effect, _)| *effect < id)
                                .map(|index| effects.remove(index).1)
                        };
                        match next {
                            None => break,
                            Some(Disposer::Sync(dispose)) => {
                                if let Err(panic) = catch_unwind(AssertUnwindSafe(dispose)) {
                                    eprintln!(
                                        "dsh: [{label}] effect disposer panicked: {}",
                                        panic_text(&*panic)
                                    );
                                }
                            }
                            Some(Disposer::Async(dispose)) => settle_async(&label, dispose).await,
                        }
                    }
                    drop(owner);
                };
                root.spawn_cleanup(self.ancestry(), Box::pin(chain));
                break;
            }
            run_disposer(root, self, dispose);
        }
        self.bound.lock().unwrap().clear();
    }

    /// Unload this fiber now and remove it (ending a scope early, such as
    /// one agent's); its asynchronous disposers join at [`Root::settle`].
    pub fn stop(self: &Arc<Self>, ctx: &Context) {
        crate::debug_assert_host_thread!();
        self.dispose(&ctx.root);
    }

    /// [`Fiber::stop`], then wait for the asynchronous disposers of this
    /// fiber and its descendants (awaited scope cleanup).
    pub async fn stop_and_settle(self: &Arc<Self>, ctx: &Context) {
        crate::debug_assert_host_thread!();
        self.dispose(&ctx.root);
        ctx.root.settle_scope(self.id).await;
    }

    /// The parent fiber (`fiber.parent.fiber`), `None` at the root or once
    /// the parent is gone (ask 57).
    pub fn parent(&self) -> Option<Arc<Fiber>> {
        self.parent.as_ref().and_then(Weak::upgrade)
    }

    /// Ids of this fiber and its ancestors, nearest first.
    pub fn ancestry(&self) -> Vec<u64> {
        let mut ids = vec![self.id];
        let mut parent = self.parent.as_ref().and_then(Weak::upgrade);
        while let Some(fiber) = parent {
            ids.push(fiber.id);
            parent = fiber.parent.as_ref().and_then(Weak::upgrade);
        }
        ids
    }

    /// Unload and remove the fiber from its root.
    pub(super) fn dispose(self: &Arc<Self>, root: &Arc<Root>) {
        if matches!(self.state(), FiberState::Disposed) {
            return;
        }
        self.unload(root);
        *self.state.lock().unwrap() = FiberState::Disposed;
        root.owned.lock().unwrap().remove(&self.id);
        root.fibers
            .lock()
            .unwrap()
            .retain(|fiber| !Arc::ptr_eq(fiber, self));
    }
}

/// Run one disposer of `owner` with panics contained.
/// Run one asynchronous disposer to its end, a panic reported, not raised.
async fn settle_async(label: &str, dispose: Box<dyn FnOnce() -> BoxFuture<'static, ()> + Send>) {
    let started = catch_unwind(AssertUnwindSafe(dispose));
    match started {
        Ok(future) => {
            if let Err(error) = crate::plugin_host::Invocation::spawn(future).await {
                eprintln!("dsh: [{label}] asynchronous disposer failed: {error}");
            }
        }
        Err(panic) => eprintln!(
            "dsh: [{label}] effect disposer panicked: {}",
            panic_text(&*panic)
        ),
    }
}

pub(super) fn run_disposer(root: &Arc<Root>, owner: &Fiber, dispose: Disposer) {
    crate::debug_assert_host_thread!();
    let outcome = catch_unwind(AssertUnwindSafe(|| match dispose {
        Disposer::Sync(dispose) => dispose(),
        Disposer::Async(dispose) => root.spawn_cleanup(owner.ancestry(), dispose()),
    }));
    if let Err(panic) = outcome {
        eprintln!(
            "dsh: [{}] effect disposer panicked: {}",
            owner.label(),
            panic_text(&*panic)
        );
    }
}

/// cosmokit `equalExceptVolatile` over fixed object paths: values at a
/// volatile path compare equal; objects above one compare key by key (an
/// absent or null object as empty); everything else compares exactly.
pub fn equal_except_volatile(a: &Value, b: &Value, paths: &[Vec<String>]) -> bool {
    fn at(a: &Value, b: &Value, paths: &[Vec<String>], path: &mut Vec<String>) -> bool {
        if paths.iter().any(|volatile| *volatile == *path) {
            return true;
        }
        let deeper = paths
            .iter()
            .any(|volatile| volatile.len() > path.len() && volatile.starts_with(path));
        let empty = serde_json::Map::new();
        let object = |value: &'_ Value| -> Option<serde_json::Map<String, Value>> {
            match value {
                Value::Object(map) => Some(map.clone()),
                Value::Null => Some(empty.clone()),
                _ => None,
            }
        };
        match (deeper, object(a), object(b)) {
            (true, Some(left), Some(right)) => left.keys().chain(right.keys()).all(|key| {
                path.push(key.clone());
                let equal = at(
                    left.get(key).unwrap_or(&Value::Null),
                    right.get(key).unwrap_or(&Value::Null),
                    paths,
                    path,
                );
                path.pop();
                equal
            }),
            _ => a == b,
        }
    }
    at(a, b, paths, &mut Vec::new())
}

fn value_at<'a>(value: &'a Value, path: &[String]) -> Option<&'a Value> {
    path.iter().try_fold(value, |value, key| value.get(key))
}
