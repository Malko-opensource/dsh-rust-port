//! The shared root, fiber-bound contexts, service provisions, listeners and
//! effects (vendor/cordis/src/context.ts, reflect.ts, registry.ts).
use super::fiber::{Bound, Disposer, Fiber, FiberState, Plugin};
use super::BoxFuture;
use serde_json::Value;
use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

pub type AnyValue = dyn Any + Send + Sync;

/// Process facts `!!js` expressions may read.
pub struct RootFacts {
    pub home: PathBuf,
    pub cwd: String,
    pub env: HashMap<String, String>,
    pub platform: &'static str,
    /// Resolve a bare package specifier (`@scope/name/package.json`).
    pub resolve_package: Box<dyn Fn(&str) -> Option<String> + Send + Sync>,
}

/// How a service appears to `!!js` expressions and to JavaScript plugins.
pub trait ServiceBridge: Send + Sync {
    /// The JSON view of the service for expression member reads.
    fn project(&self) -> Option<Value> {
        None
    }
    /// Call one method on behalf of a JavaScript plugin running in `caller`.
    fn call(
        &self,
        _caller: Context,
        method: String,
        _args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        Box::pin(async move { Err(format!("{method}() is not available to JavaScript plugins")) })
    }
    /// Open one stream-mode Remote method (`@Remote({ mode: 'stream' })`,
    /// ask 55) on behalf of `caller`; `signal` aborts it.
    fn open(
        &self,
        _caller: Context,
        method: String,
        _args: Vec<Value>,
        _signal: super::registries::Signal,
    ) -> BoxFuture<
        'static,
        Result<super::remote_stream::BoxRemoteStream, super::remote_error::RemoteError>,
    > {
        Box::pin(async move { Err(super::remote_stream::unavailable(&method)) })
    }
}

pub(super) struct Provision {
    id: u64,
    name: String,
    label: String,
    value: Arc<AnyValue>,
    bridge: Option<Arc<dyn ServiceBridge>>,
    owner: std::sync::Weak<Fiber>,
}

struct Hook {
    id: u64,
    name: &'static str,
    /// Receiver of the registering fiber; `None` hears every receiver.
    receiver: Option<Arc<str>>,
    /// Id of the registering fiber (the Cordis owner `ctx.fiber`).
    owner: u64,
    listener: Arc<AnyValue>,
}

#[derive(Default)]
struct Refresh {
    running: bool,
    dirty: bool,
}

/// State shared by every context of one application.
pub struct Root {
    pub facts: RootFacts,
    services: Mutex<Vec<Provision>>,
    hooks: Mutex<Vec<Hook>>,
    pub(super) fibers: Mutex<Vec<Arc<Fiber>>>,
    next: AtomicU64,
    refresh: Mutex<Refresh>,
    root_fiber: Mutex<Option<Arc<Fiber>>>,
    /// Started asynchronous disposers, with their owner's fiber ancestry
    /// and a completion every settler can await (none takes it from another).
    cleanups: Mutex<Vec<(Vec<u64>, tokio::sync::watch::Receiver<bool>)>>,
    /// Fibers whose disposal belongs to an owner (an agent scope, ended by
    /// its agent's teardown): root shutdown leaves them to that owner.
    pub(super) owned: Mutex<std::collections::HashSet<u64>>,
    /// Set when [`Context::dispose_all`] starts: the root is unloading.
    unloading: std::sync::atomic::AtomicBool,
}

/// Clears the running flag even when a check panics.
struct RefreshGuard<'a>(&'a Mutex<Refresh>);
impl Drop for RefreshGuard<'_> {
    fn drop(&mut self) {
        let mut refresh = self.0.lock().unwrap_or_else(|e| e.into_inner());
        refresh.running = false;
    }
}

impl Root {
    /// Create the application root and its always-active root fiber.
    pub fn new(facts: RootFacts) -> Context {
        let root = Arc::new(Root {
            facts,
            services: Mutex::default(),
            hooks: Mutex::default(),
            fibers: Mutex::default(),
            next: AtomicU64::new(1),
            refresh: Mutex::default(),
            root_fiber: Mutex::default(),
            cleanups: Mutex::default(),
            owned: Mutex::default(),
            unloading: std::sync::atomic::AtomicBool::new(false),
        });
        let fiber = Fiber::root();
        *root.root_fiber.lock().unwrap() = Some(fiber.clone());
        Context { root, fiber }
    }

    /// Whether the root started unloading ([`Context::dispose_all`]):
    /// cordis refuses new effects under an unloading root
    /// (`INACTIVE_EFFECT`).
    pub fn is_unloading(&self) -> bool {
        self.unloading.load(Ordering::SeqCst)
    }

    pub(super) fn next_id(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    /// Re-check every fiber's injections until no fiber changes state.
    pub(super) fn refresh(self: &Arc<Self>) {
        crate::debug_assert_host_thread!();
        {
            let mut refresh = self.refresh.lock().unwrap();
            if refresh.running {
                refresh.dirty = true;
                return;
            }
            refresh.running = true;
        }
        let _guard = RefreshGuard(&self.refresh);
        loop {
            self.refresh.lock().unwrap().dirty = false;
            let fibers = self.fibers.lock().unwrap().clone();
            for fiber in fibers {
                fiber.check(self);
            }
            if !self.refresh.lock().unwrap().dirty {
                return;
            }
        }
    }

    /// The live provision of `name` under `label`.
    pub(super) fn find(&self, name: &str, label: &str) -> Option<Bound> {
        self.services
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.name == name && p.label == label)
            // A provider still activating asynchronously does not serve.
            .filter(|p| {
                p.owner
                    .upgrade()
                    .map_or(true, |fiber| !fiber.deferring.load(Ordering::SeqCst))
            })
            .map(|p| Bound {
                id: p.id,
                value: p.value.clone(),
                bridge: p.bridge.clone(),
                owner: p.owner.clone(),
            })
    }

    /// Start an asynchronous disposer; [`Root::settle`] joins it.
    pub(super) fn spawn_cleanup(&self, ancestry: Vec<u64>, cleanup: BoxFuture<'static, ()>) {
        crate::debug_assert_host_thread!();
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                let (done, completion) = tokio::sync::watch::channel(false);
                // The cleanup keeps the disposing caller's invocation.
                let cleanup: BoxFuture<'static, ()> =
                    match crate::plugin_host::Invocation::current() {
                        Some(id) => Box::pin(id.scope(cleanup)),
                        None => cleanup,
                    };
                let task = runtime.spawn(cleanup);
                runtime.spawn(async move {
                    if let Err(error) = task.await {
                        eprintln!("dsh: asynchronous disposer failed: {error}");
                    }
                    done.send_replace(true);
                });
                self.cleanups.lock().unwrap().push((ancestry, completion));
            }
            Err(_) => match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime.block_on(cleanup),
                Err(error) => eprintln!("dsh: cannot run an asynchronous disposer: {error}"),
            },
        }
    }

    /// Wait for every started asynchronous disposer, including those that
    /// start while waiting.
    pub async fn settle(&self) {
        self.settle_matching(|_| true).await;
    }

    /// Wait for the unfinished disposers whose ancestry matches; finished
    /// ones are dropped, unfinished ones stay visible to other settlers.
    async fn settle_matching(&self, matches: impl Fn(&[u64]) -> bool) {
        loop {
            let pending: Vec<tokio::sync::watch::Receiver<bool>> = {
                let mut cleanups = self.cleanups.lock().unwrap();
                cleanups.retain(|(_, done)| !*done.borrow());
                cleanups
                    .iter()
                    .filter(|(ancestry, _)| matches(ancestry))
                    .map(|(_, done)| done.clone())
                    .collect()
            };
            if pending.is_empty() {
                return;
            }
            for mut done in pending {
                // A dropped sender means the watcher ended: also settled.
                let _ = done.wait_for(|done| *done).await;
            }
        }
    }

    /// Wait for the started asynchronous disposers of fiber `scope` and its
    /// descendants, including those that start while waiting.
    pub(super) async fn settle_scope(&self, scope: u64) {
        self.settle_matching(|ancestry| ancestry.contains(&scope))
            .await;
    }

    /// Fibers that never activated, with what they still wait for.
    pub fn diagnostics(self: &Arc<Self>) -> Vec<String> {
        let fibers = self.fibers.lock().unwrap().clone();
        let mut out = Vec::new();
        for fiber in fibers {
            let ctx = Context {
                root: self.clone(),
                fiber: fiber.clone(),
            };
            match fiber.state() {
                FiberState::Pending => {
                    let missing: Vec<&str> = fiber
                        .inject
                        .required
                        .iter()
                        .map(String::as_str)
                        .filter(|name| !ctx.has(name))
                        .collect();
                    out.push(format!(
                        "{} is inactive: missing service(s) {}",
                        fiber.label(),
                        missing.join(", ")
                    ));
                }
                FiberState::Failed => out.push(format!(
                    "{} failed: {}",
                    fiber.label(),
                    fiber.error().unwrap_or_default()
                )),
                _ => {}
            }
        }
        out
    }
}

/// A handle on the root as seen from one fiber.
#[derive(Clone)]
pub struct Context {
    pub(super) root: Arc<Root>,
    pub(super) fiber: Arc<Fiber>,
}

/// An effect registered on a fiber; disposed with it, or earlier by [`Effect::dispose`].
pub struct Effect {
    fiber: Weak<Fiber>,
    root: Weak<Root>,
    id: u64,
}

impl Effect {
    /// Run the disposer now and forget it.
    pub fn dispose(self) {
        if let (Some(fiber), Some(root)) = (self.fiber.upgrade(), self.root.upgrade()) {
            if let Some(dispose) = fiber.take_effect(self.id) {
                super::fiber::run_disposer(&root, &fiber, dispose);
            }
        }
    }
}

/// Options of a child fiber created by the loader or by `ctx.plugin()`.
#[derive(Default, Clone)]
pub struct Scope {
    /// Loader entry id.
    pub entry_id: Option<String>,
    /// Service name → isolation label below this fiber.
    pub isolate: BTreeMap<String, String>,
    /// Extra required services (`inject` in the entry options).
    pub inject: Vec<String>,
    /// Resolution base of relative specifiers and `baseUrl` in expressions.
    pub base_url: Option<String>,
    /// Event receiver of the new subtree (an agent id); inherited when unset.
    pub receiver: Option<String>,
}

impl Context {
    pub fn root(&self) -> &Arc<Root> {
        &self.root
    }
    pub fn facts(&self) -> &RootFacts {
        &self.root.facts
    }
    pub fn fiber(&self) -> &Arc<Fiber> {
        &self.fiber
    }
    pub fn base_url(&self) -> Option<&str> {
        self.fiber.base_url.as_deref()
    }

    /// The isolation label `name` resolves in below this context.
    pub fn label(&self, name: &str) -> String {
        self.fiber.isolate.get(name).cloned().unwrap_or_default()
    }

    /// The implementation this context reads for `name`: the one its fiber
    /// bound at activation while the fiber holds it, else the live one.
    fn resolve(&self, name: &str) -> Option<Bound> {
        if let Some(bound) = self.fiber.bound.lock().unwrap().get(name) {
            return bound.live().then(|| bound.clone());
        }
        self.root.find(name, &self.label(name)).filter(Bound::live)
    }

    pub fn has(&self, name: &str) -> bool {
        self.resolve(name).is_some()
    }

    /// The service `name` as provided, if any.
    pub fn get_any(&self, name: &str) -> Option<Arc<AnyValue>> {
        self.resolve(name).map(|bound| bound.value)
    }

    /// The service `name` downcast to its provided type.
    pub fn get<T: Send + Sync + 'static>(&self, name: &str) -> Option<Arc<T>> {
        self.get_any(name)
            .and_then(|value| value.downcast::<T>().ok())
    }

    /// The JavaScript and expression bridge of `name`.
    pub fn bridge(&self, name: &str) -> Option<Arc<dyn ServiceBridge>> {
        self.resolve(name).and_then(|bound| bound.bridge)
    }

    /// Provide a service owned by this fiber (`ctx.provide` / `new Service(ctx, name)`).
    pub fn provide<T: Send + Sync + 'static>(
        &self,
        name: &str,
        value: Arc<T>,
        bridge: Option<Arc<dyn ServiceBridge>>,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.fiber.assert_active()?;
        let label = self.label(name);
        let id = self.root.next_id();
        {
            let mut services = self.root.services.lock().unwrap();
            if services.iter().any(|p| p.name == name && p.label == label) {
                return Err(format!(
                    "service \"{name}\" is already provided in this scope"
                ));
            }
            services.push(Provision {
                id,
                name: name.to_owned(),
                label,
                value,
                bridge,
                owner: Arc::downgrade(&self.fiber),
            });
        }
        let root = Arc::downgrade(&self.root);
        let effect = self.effect(move || {
            if let Some(root) = root.upgrade() {
                root.services.lock().unwrap().retain(|p| p.id != id);
                root.refresh();
            }
        })?;
        self.root.refresh();
        Ok(effect)
    }

    pub(super) fn add_hook(
        &self,
        name: &'static str,
        listener: Arc<AnyValue>,
        prepend: bool,
    ) -> Result<Effect, String> {
        self.fiber.assert_active()?;
        let id = self.root.next_id();
        {
            let mut hooks = self.root.hooks.lock().unwrap();
            let hook = Hook {
                id,
                name,
                receiver: self.fiber.receiver.clone(),
                owner: self.fiber.id,
                listener,
            };
            if prepend {
                hooks.insert(0, hook);
            } else {
                hooks.push(hook);
            }
        }
        let root = Arc::downgrade(&self.root);
        self.effect(move || {
            if let Some(root) = root.upgrade() {
                root.hooks.lock().unwrap().retain(|hook| hook.id != id);
            }
        })
    }

    /// Listeners of `name`; with a receiver, only those registered without
    /// one or for that receiver (the Cordis receiver filter).
    pub(super) fn hooks(&self, name: &str, receiver: Option<&str>) -> Vec<Arc<AnyValue>> {
        self.root
            .hooks
            .lock()
            .unwrap()
            .iter()
            .filter(|hook| hook.name == name)
            .filter(|hook| match (receiver, &hook.receiver) {
                (Some(receiver), Some(own)) => **own == *receiver,
                _ => true,
            })
            .map(|hook| hook.listener.clone())
            .collect()
    }

    /// Listeners of `name` registered by the fiber `owner` itself.
    pub(super) fn hooks_owned(&self, name: &str, owner: u64) -> Vec<Arc<AnyValue>> {
        self.root
            .hooks
            .lock()
            .unwrap()
            .iter()
            .filter(|hook| hook.name == name && hook.owner == owner)
            .map(|hook| hook.listener.clone())
            .collect()
    }

    /// Async activation (ask 23): the fiber stays `Loading` (its services
    /// unserved, its dependents pending) until `work` resolves; an `Err`
    /// fails the fiber and unloads it. Only while `apply` runs.
    pub fn defer_activation(
        &self,
        work: BoxFuture<'static, Result<(), String>>,
    ) -> Result<(), String> {
        self.fiber.defer(work)
    }

    /// `scopeOf(ctx)` with ancestry (ask 2): this context's fiber id and its
    /// ancestors', nearest first. A registry keys scope-dependent state by
    /// it and selects layers by membership.
    pub fn scope_chain(&self) -> Vec<u64> {
        self.fiber.ancestry()
    }

    /// The receiver this context's listeners are scoped to.
    pub fn receiver(&self) -> Option<&str> {
        self.fiber.receiver.as_deref()
    }

    /// Register a disposer owned by this fiber (`ctx.effect`).
    pub fn effect(&self, dispose: impl FnOnce() + Send + 'static) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.push(Disposer::Sync(Box::new(dispose)))
    }

    /// Register an asynchronous disposer; unloading starts it and
    /// [`Root::settle`] (and [`Context::dispose_all`]) joins it.
    pub fn effect_async(
        &self,
        dispose: impl FnOnce() -> BoxFuture<'static, ()> + Send + 'static,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.push(Disposer::Async(Box::new(dispose)))
    }

    fn push(&self, dispose: Disposer) -> Result<Effect, String> {
        self.fiber.assert_active()?;
        let id = self.root.next_id();
        self.fiber.push_effect(id, dispose);
        Ok(Effect {
            fiber: Arc::downgrade(&self.fiber),
            root: Arc::downgrade(&self.root),
            id,
        })
    }

    /// Start a child plugin below this context (`ctx.plugin`).
    pub fn plugin(
        &self,
        plugin: Arc<dyn Plugin>,
        config: Value,
        scope: Scope,
    ) -> Result<Arc<Fiber>, String> {
        crate::debug_assert_host_thread!();
        self.child_fiber(plugin, config, scope, false)
    }

    fn child_fiber(
        &self,
        plugin: Arc<dyn Plugin>,
        config: Value,
        scope: Scope,
        owned: bool,
    ) -> Result<Arc<Fiber>, String> {
        self.fiber.assert_active()?;
        let mut isolate = self.fiber.isolate.clone();
        isolate.extend(scope.isolate);
        let mut inject = plugin.inject();
        for name in scope.inject {
            if !inject.required.contains(&name) {
                inject.required.push(name);
            }
        }
        let fiber = Fiber::child(
            self.root.next_id(),
            &self.fiber,
            plugin,
            config,
            inject,
            isolate,
            scope.base_url.or_else(|| self.fiber.base_url.clone()),
            scope.entry_id,
            scope
                .receiver
                .map(Arc::from)
                .or_else(|| self.fiber.receiver.clone()),
        );
        self.root.fibers.lock().unwrap().push(fiber.clone());
        if owned {
            self.root.owned.lock().unwrap().insert(fiber.id);
        } else {
            let child = Arc::downgrade(&fiber);
            let root = Arc::downgrade(&self.root);
            self.effect(move || {
                if let (Some(child), Some(root)) = (child.upgrade(), root.upgrade()) {
                    child.dispose(&root);
                }
            })?;
        }
        self.root.refresh();
        Ok(fiber)
    }

    /// [`Context::plugin`] for a scope whose owner ends it (an agent's
    /// scope, ended by the agent's teardown): neither this fiber's unload
    /// nor root shutdown disposes it while its owner still runs; root
    /// shutdown disposes it only after every other disposer has settled.
    pub fn owned_plugin(
        &self,
        plugin: Arc<dyn Plugin>,
        config: Value,
        scope: Scope,
    ) -> Result<Arc<Fiber>, String> {
        crate::debug_assert_host_thread!();
        self.child_fiber(plugin, config, scope, true)
    }

    /// The context of another fiber of the same root.
    pub fn for_fiber(&self, fiber: Arc<Fiber>) -> Context {
        Context {
            root: self.root.clone(),
            fiber,
        }
    }

    /// Report a non-fatal problem attributed to this fiber.
    pub fn warn(&self, message: impl std::fmt::Display) {
        eprintln!("dsh: [{}] {message}", self.fiber.label());
    }

    /// Dispose every fiber below the root, newest first, then the root's
    /// own effects, and wait for every asynchronous disposer.
    pub async fn dispose_all(&self) {
        self.root.unloading.store(true, Ordering::SeqCst);
        let fibers: Vec<_> = self
            .root
            .fibers
            .lock()
            .unwrap()
            .iter()
            .rev()
            .cloned()
            .collect();
        let owned = self.root.owned.lock().unwrap().clone();
        for fiber in fibers.iter().filter(|fiber| !owned.contains(&fiber.id)) {
            fiber.dispose(&self.root);
        }
        let root_fiber = self.root.root_fiber.lock().unwrap().clone();
        if let Some(fiber) = root_fiber {
            fiber.unload(&self.root);
        }
        self.root.settle().await;
        // Owned scopes whose owner did not end them.
        for fiber in fibers.iter().filter(|fiber| owned.contains(&fiber.id)) {
            fiber.dispose(&self.root);
        }
        self.root.settle().await;
    }

    /// The root fiber's context.
    pub fn root_context(&self) -> Context {
        let fiber = self
            .root
            .root_fiber
            .lock()
            .unwrap()
            .clone()
            .expect("root fiber");
        Context {
            root: self.root.clone(),
            fiber,
        }
    }
}
