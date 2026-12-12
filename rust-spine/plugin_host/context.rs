//! The shared root, fiber-bound contexts, service provisions, listeners and
//! effects (vendor/cordis/src/context.ts, reflect.ts, registry.ts).
use super::fiber::{Fiber, FiberState, Plugin};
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
}

pub(super) struct Provision {
    id: u64,
    name: String,
    label: String,
    value: Arc<AnyValue>,
    bridge: Option<Arc<dyn ServiceBridge>>,
}

struct Hook {
    id: u64,
    name: &'static str,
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
        });
        let fiber = Fiber::root();
        *root.root_fiber.lock().unwrap() = Some(fiber.clone());
        Context { root, fiber }
    }

    pub(super) fn next_id(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    /// Re-check every fiber's injections until no fiber changes state.
    pub(super) fn refresh(self: &Arc<Self>) {
        {
            let mut refresh = self.refresh.lock().unwrap();
            if refresh.running {
                refresh.dirty = true;
                return;
            }
            refresh.running = true;
        }
        loop {
            self.refresh.lock().unwrap().dirty = false;
            let fibers = self.fibers.lock().unwrap().clone();
            for fiber in fibers {
                fiber.check(self);
            }
            let mut refresh = self.refresh.lock().unwrap();
            if !refresh.dirty {
                refresh.running = false;
                return;
            }
        }
    }

    fn find(&self, name: &str, label: &str) -> Option<(Arc<AnyValue>, Option<Arc<dyn ServiceBridge>>)> {
        self.services
            .lock()
            .unwrap()
            .iter()
            .find(|p| p.name == name && p.label == label)
            .map(|p| (p.value.clone(), p.bridge.clone()))
    }

    /// Fibers that never activated, with what they still wait for.
    pub fn diagnostics(self: &Arc<Self>) -> Vec<String> {
        let fibers = self.fibers.lock().unwrap().clone();
        let mut out = Vec::new();
        for fiber in fibers {
            let ctx = Context { root: self.clone(), fiber: fiber.clone() };
            match fiber.state() {
                FiberState::Pending => {
                    let missing: Vec<&str> = fiber
                        .inject
                        .required
                        .iter()
                        .map(String::as_str)
                        .filter(|name| !ctx.has(name))
                        .collect();
                    out.push(format!("{} is inactive: missing service(s) {}", fiber.label(), missing.join(", ")));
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
    id: u64,
}

impl Effect {
    /// Run the disposer now and forget it.
    pub fn dispose(self) {
        if let Some(fiber) = self.fiber.upgrade() {
            if let Some(dispose) = fiber.take_effect(self.id) {
                dispose();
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

    pub fn has(&self, name: &str) -> bool {
        self.root.find(name, &self.label(name)).is_some()
    }

    /// The service `name` as provided, if any.
    pub fn get_any(&self, name: &str) -> Option<Arc<AnyValue>> {
        self.root.find(name, &self.label(name)).map(|(value, _)| value)
    }

    /// The service `name` downcast to its provided type.
    pub fn get<T: Send + Sync + 'static>(&self, name: &str) -> Option<Arc<T>> {
        self.get_any(name).and_then(|value| value.downcast::<T>().ok())
    }

    /// The JavaScript and expression bridge of `name`.
    pub fn bridge(&self, name: &str) -> Option<Arc<dyn ServiceBridge>> {
        self.root.find(name, &self.label(name)).and_then(|(_, bridge)| bridge)
    }

    /// Provide a service owned by this fiber (`ctx.provide` / `new Service(ctx, name)`).
    pub fn provide<T: Send + Sync + 'static>(
        &self,
        name: &str,
        value: Arc<T>,
        bridge: Option<Arc<dyn ServiceBridge>>,
    ) -> Result<Effect, String> {
        self.fiber.assert_active()?;
        let label = self.label(name);
        let id = self.root.next_id();
        {
            let mut services = self.root.services.lock().unwrap();
            if services.iter().any(|p| p.name == name && p.label == label) {
                return Err(format!("service \"{name}\" is already provided in this scope"));
            }
            services.push(Provision {
                id,
                name: name.to_owned(),
                label,
                value,
                bridge,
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

    pub(super) fn add_hook(&self, name: &'static str, listener: Arc<AnyValue>, prepend: bool) -> Result<Effect, String> {
        self.fiber.assert_active()?;
        let id = self.root.next_id();
        {
            let mut hooks = self.root.hooks.lock().unwrap();
            let hook = Hook { id, name, listener };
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

    pub(super) fn hooks(&self, name: &str) -> Vec<Arc<AnyValue>> {
        self.root
            .hooks
            .lock()
            .unwrap()
            .iter()
            .filter(|hook| hook.name == name)
            .map(|hook| hook.listener.clone())
            .collect()
    }

    /// Register a disposer owned by this fiber (`ctx.effect`).
    pub fn effect(&self, dispose: impl FnOnce() + Send + 'static) -> Result<Effect, String> {
        self.fiber.assert_active()?;
        let id = self.root.next_id();
        self.fiber.push_effect(id, Box::new(dispose));
        Ok(Effect {
            fiber: Arc::downgrade(&self.fiber),
            id,
        })
    }

    /// Start a child plugin below this context (`ctx.plugin`).
    pub fn plugin(&self, plugin: Arc<dyn Plugin>, config: Value, scope: Scope) -> Result<Arc<Fiber>, String> {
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
        );
        self.root.fibers.lock().unwrap().push(fiber.clone());
        let child = Arc::downgrade(&fiber);
        let root = Arc::downgrade(&self.root);
        self.effect(move || {
            if let (Some(child), Some(root)) = (child.upgrade(), root.upgrade()) {
                child.dispose(&root);
            }
        })?;
        self.root.refresh();
        Ok(fiber)
    }

    /// The context of another fiber of the same root.
    pub fn for_fiber(&self, fiber: Arc<Fiber>) -> Context {
        Context { root: self.root.clone(), fiber }
    }

    /// Report a non-fatal problem attributed to this fiber.
    pub fn warn(&self, message: impl std::fmt::Display) {
        eprintln!("dsh: [{}] {message}", self.fiber.label());
    }

    /// Dispose every fiber below the root, newest first.
    pub fn dispose_all(&self) {
        let fibers: Vec<_> = self.root.fibers.lock().unwrap().iter().rev().cloned().collect();
        for fiber in fibers {
            fiber.dispose(&self.root);
        }
    }

    /// The root fiber's context.
    pub fn root_context(&self) -> Context {
        let fiber = self.root.root_fiber.lock().unwrap().clone().expect("root fiber");
        Context { root: self.root.clone(), fiber }
    }
}
