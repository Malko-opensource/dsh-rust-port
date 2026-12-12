//! `@deepseek-ai/dsh-client-hmr`, host half (packages/client/hmr/src/index.ts
//! and plugin-events.ts, pinned 841f76d): one stat poll over every graph
//! row's client bundle reports changes through `clientModules.rebuilt(id)`,
//! and the `pluginEvents` service streams the Web client graph to the
//! browser half (app/src/client-modules/packages/client/hmr/src/client/):
//! every generation opens with a complete `baseline` frame, followed by
//! ordered `graph` and `rebuilt` increments.
//!
//! The plugin requires `clientModules` ([`ClientModules`], provided as
//! `Arc<ClientModulesService>`), which no Rust port provides yet, so it stays
//! pending until one does. `pluginEvents` is provided as an
//! `Arc<PluginEvents>` service; binding `follow` to the Remote gateway
//! (`pluginEvents/follow`, access policy, the calling Peer's principal) is the
//! gateway owner's step.
#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::Context;

pub const PACKAGE: &str = "@deepseek-ai/dsh-client-hmr";
pub const CLIENT_MODULES_SERVICE: &str = "clientModules";
pub const PLUGIN_EVENTS_SERVICE: &str = "pluginEvents";

/// `ClientArtifactBaseline`: the executable bundle metadata that drives reloads.
#[derive(Clone, Debug, PartialEq)]
pub struct ClientArtifactBaseline {
    pub path: std::path::PathBuf,
    pub mtime_ms: f64,
    pub ctime_ms: f64,
    pub size: u64,
}

/// A thrown error with its Node `code`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleError {
    pub code: Option<String>,
    pub message: String,
}

pub type Unsubscribe = Box<dyn FnOnce() + Send>;

/// The `clientModules` members client-hmr reads (dsh-client-modules'
/// `ClientModuleRegistry`). Graphs are `WebBootGraph` JSON.
pub trait ClientModules: Send + Sync {
    fn graph(&self) -> Value;
    /// The graph as a Peer may see it; `None` is the owner.
    fn graph_for(&self, principal: Option<&Value>) -> Value;
    fn artifact_baseline(&self, id: &str) -> Option<ClientArtifactBaseline>;
    /// Publish a rebuilt bundle; returns the new revision.
    fn rebuilt(&self, id: &str) -> Result<String, ModuleError>;
    fn on_graph_changed(&self, listener: Arc<dyn Fn() + Send + Sync>) -> Unsubscribe;
    fn on_rebuilt(&self, listener: Arc<dyn Fn(&str, &str) + Send + Sync>) -> Unsubscribe;
}
pub struct ClientModulesService(pub Arc<dyn ClientModules>);

/// Plugin config: `pollIntervalMs` (default 500, at least 1, whole number).
fn poll_interval(config: &Value) -> Result<Duration, String> {
    match config.get("pollIntervalMs") {
        None | Some(Value::Null) => Ok(Duration::from_millis(500)),
        Some(value) => match value.as_f64() {
            Some(ms) if ms >= 1.0 && ms.fract() == 0.0 => Ok(Duration::from_millis(ms as u64)),
            _ => Err(format!("expected integer >= 1 but got {value} at pollIntervalMs")),
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BundleStat {
    mtime_ms: f64,
    ctime_ms: f64,
    size: u64,
}

fn bundle_stat(path: &std::path::Path) -> std::io::Result<BundleStat> {
    let metadata = std::fs::metadata(path)?;
    #[cfg(unix)]
    let (mtime_ms, ctime_ms) = {
        use std::os::unix::fs::MetadataExt;
        (
            metadata.mtime() as f64 * 1000.0 + metadata.mtime_nsec() as f64 / 1e6,
            if crate::plugins::hmr::mutant(14) { 0.0 } else { metadata.ctime() as f64 * 1000.0 + metadata.ctime_nsec() as f64 / 1e6 },
        )
    };
    #[cfg(not(unix))]
    let (mtime_ms, ctime_ms) = {
        let ms = |time: std::io::Result<std::time::SystemTime>| {
            time.ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0)
        };
        (ms(metadata.modified()), ms(metadata.created()))
    };
    Ok(BundleStat { mtime_ms, ctime_ms, size: metadata.len() })
}

struct WatchedBundle {
    path: std::path::PathBuf,
    stat: BundleStat,
    dirty: bool,
}

/// The HMR-owned stat poll over every graph row's client bundle.
pub struct BundleWatches {
    modules: Arc<dyn ClientModules>,
    watched: Mutex<indexmap::IndexMap<String, WatchedBundle>>,
    warn: Arc<dyn Fn(String) + Send + Sync>,
}

impl BundleWatches {
    pub fn new(modules: Arc<dyn ClientModules>, warn: Arc<dyn Fn(String) + Send + Sync>) -> Arc<Self> {
        Arc::new(Self { modules, watched: Mutex::default(), warn })
    }

    /// Publish one row: an `ENOENT` from `rebuilt` (the bundle renamed during
    /// publication) keeps the row dirty with its old baseline; any other
    /// failure is logged and the baseline still advances.
    fn publish(&self, id: &str, current: BundleStat) {
        match self.modules.rebuilt(id) {
            Err(error) if error.code.as_deref() == Some("ENOENT") => {
                if let Some(watch) = self.watched.lock().unwrap().get_mut(id) {
                    watch.dirty = true;
                }
                if !crate::plugins::hmr::mutant(8) { return; }
            }
            Err(error) => (self.warn)(error.message),
            Ok(_) => {}
        }
        if let Some(watch) = self.watched.lock().unwrap().get_mut(id) {
            watch.stat = current;
            watch.dirty = false;
        }
    }

    fn watch_row(&self, id: &str, baseline: ClientArtifactBaseline) {
        let stat = BundleStat { mtime_ms: baseline.mtime_ms, ctime_ms: baseline.ctime_ms, size: baseline.size };
        let path = baseline.path.clone();
        self.watched.lock().unwrap().insert(id.to_owned(), WatchedBundle { path: path.clone(), stat, dirty: false });
        let current = match bundle_stat(&path) {
            Ok(current) => current,
            Err(error) => {
                if let Some(watch) = self.watched.lock().unwrap().get_mut(id) {
                    watch.dirty = true;
                }
                if error.kind() != std::io::ErrorKind::NotFound {
                    (self.warn)(error.to_string());
                }
                return;
            }
        };
        // The module host captured its baseline before reading the bytes in
        // the startup batch: only a mismatch crosses into publication.
        if current != stat {
            self.publish(id, current);
        }
    }

    /// One poll over every watched bundle.
    pub fn poll(&self) {
        let rows: Vec<(String, std::path::PathBuf)> =
            self.watched.lock().unwrap().iter().map(|(id, watch)| (id.clone(), watch.path.clone())).collect();
        for (id, path) in rows {
            let current = match bundle_stat(&path) {
                Ok(current) => current,
                Err(error) => {
                    if let Some(watch) = self.watched.lock().unwrap().get_mut(&id) {
                        watch.dirty = true;
                    }
                    if error.kind() != std::io::ErrorKind::NotFound {
                        (self.warn)(error.to_string());
                    }
                    continue;
                }
            };
            let unchanged = self
                .watched
                .lock()
                .unwrap()
                .get(&id)
                .is_none_or(|watch| !watch.dirty && watch.stat == current);
            if unchanged {
                continue;
            }
            self.publish(&id, current);
        }
    }

    /// Diff the watch set against the current graph: drop watches for removed
    /// rows (or rows whose bundle moved), add watches for new rows.
    pub fn sync(&self) {
        let graph = self.modules.graph();
        let mut rows = indexmap::IndexMap::new();
        for entry in graph.get("entries").and_then(Value::as_array).into_iter().flatten() {
            let Some(id) = entry.get("id").and_then(Value::as_str) else { continue };
            if let Some(baseline) = self.modules.artifact_baseline(id) {
                rows.insert(id.to_owned(), baseline);
            }
        }
        self.watched.lock().unwrap().retain(|id, watch| rows.get(id).is_some_and(|row| row.path == watch.path));
        for (id, baseline) in rows {
            let known = self.watched.lock().unwrap().contains_key(&id);
            if !known {
                self.watch_row(&id, baseline);
            }
        }
    }

    pub fn clear(&self) {
        self.watched.lock().unwrap().clear();
    }
}

/// Ordered increments of one stream generation.
struct Follower {
    principal: Option<Value>,
    frames: Mutex<VecDeque<Value>>,
    closed: AtomicBool,
    wake: tokio::sync::Notify,
}

impl Follower {
    fn push(&self, frame: Value) {
        self.frames.lock().unwrap().push_back(frame);
        self.wake.notify_one();
    }
    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        self.wake.notify_one();
    }
}

/// The `pluginEvents` service (`PluginEvents`, a TypertRemoteService).
pub struct PluginEvents {
    modules: Arc<dyn ClientModules>,
    followers: Mutex<Vec<Arc<Follower>>>,
}

impl PluginEvents {
    pub fn new(modules: Arc<dyn ClientModules>) -> Arc<Self> {
        Arc::new(Self { modules, followers: Mutex::default() })
    }

    /// Subscribe to graph and rebuild changes; the returned disposer ends
    /// every open stream.
    pub fn attach(self: &Arc<Self>) -> Unsubscribe {
        let graph = {
            let this = Arc::downgrade(self);
            self.modules.on_graph_changed(Arc::new(move || {
                if let Some(this) = this.upgrade() {
                    this.publish_graph();
                }
            }))
        };
        let rebuilt = {
            let this = Arc::downgrade(self);
            self.modules.on_rebuilt(Arc::new(move |id: &str, rev: &str| {
                if let Some(this) = this.upgrade() {
                    this.publish(json!({ "type": "rebuilt", "id": id, "rev": rev }));
                }
            }))
        };
        let this = self.clone();
        Box::new(move || {
            graph();
            rebuilt();
            for follower in std::mem::take(&mut *this.followers.lock().unwrap()) {
                follower.close();
            }
        })
    }

    fn publish(&self, frame: Value) {
        for follower in self.followers.lock().unwrap().iter() {
            follower.push(frame.clone());
        }
    }

    fn publish_graph(&self) {
        for follower in self.followers.lock().unwrap().iter() {
            let graph = self.modules.graph_for(if crate::plugins::hmr::mutant(9) { None } else { follower.principal.as_ref() });
            follower.push(json!({ "type": "graph", "graph": graph }));
        }
    }

    /// Follow graph and rebuild changes. `principal` is the calling Peer's
    /// principal (`None` for the owner); `signal` cancels the generation.
    /// Nothing runs until the first [`FollowStream::next`], as with the
    /// original async generator.
    pub fn follow(self: &Arc<Self>, principal: Option<Value>, signal: Signal) -> FollowStream {
        FollowStream { events: self.clone(), principal, signal, state: State::Fresh }
    }
}

enum State {
    Fresh,
    Following(Arc<Follower>),
    Done,
}

/// One `pluginEvents/follow` generation.
pub struct FollowStream {
    events: Arc<PluginEvents>,
    principal: Option<Value>,
    signal: Signal,
    state: State,
}

impl FollowStream {
    /// The next frame; `Ok(None)` once the stream ended. A signal that is
    /// already aborted rejects the first call.
    pub async fn next(&mut self) -> Result<Option<Value>, String> {
        let follower = match &self.state {
            State::Done => return Ok(None),
            State::Fresh => {
                if *self.signal.borrow() {
                    self.state = State::Done;
                    return Err("This operation was aborted".into());
                }
                let follower = Arc::new(Follower {
                    principal: self.principal.clone(),
                    frames: Mutex::default(),
                    closed: AtomicBool::new(false),
                    wake: tokio::sync::Notify::new(),
                });
                // Listeners attach before the baseline is read.
                self.events.followers.lock().unwrap().push(follower.clone());
                self.state = State::Following(follower.clone());
                let graph = self.events.modules.graph_for(follower.principal.as_ref());
                return Ok(Some(json!({ "type": "baseline", "graph": graph })));
            }
            State::Following(follower) => follower.clone(),
        };
        loop {
            if *self.signal.borrow() {
                follower.close();
            }
            if follower.closed.load(Ordering::SeqCst) {
                self.finish();
                return Ok(None);
            }
            if let Some(frame) = follower.frames.lock().unwrap().pop_front() {
                return Ok(Some(frame));
            }
            let mut signal = self.signal.clone();
            tokio::select! {
                _ = follower.wake.notified() => {}
                _ = signal.wait_for(|aborted| *aborted) => {}
            }
        }
    }

    fn finish(&mut self) {
        if let State::Following(follower) = std::mem::replace(&mut self.state, State::Done) {
            self.events.followers.lock().unwrap().retain(|other| !Arc::ptr_eq(other, &follower));
            follower.close();
        }
    }
}

impl Drop for FollowStream {
    fn drop(&mut self) {
        self.finish();
    }
}

/// The plugin (`apply` of src/index.ts).
pub struct ClientHmrPlugin;

impl Plugin for ClientHmrPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }

    fn inject(&self) -> Inject {
        Inject::required(&[CLIENT_MODULES_SERVICE])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let interval = poll_interval(&config)?;
        let modules = ctx
            .get::<ClientModulesService>(CLIENT_MODULES_SERVICE)
            .ok_or("clientModules is not available")?
            .0
            .clone();
        let warn_ctx = ctx.for_fiber(ctx.fiber().clone());
        let watches = BundleWatches::new(modules.clone(), Arc::new(move |line| warn_ctx.warn(line)));
        // Initial sync covers rows already in the graph; the subscription
        // covers rows arriving later.
        watches.sync();
        let unsubscribe = {
            let watches = Arc::downgrade(&watches);
            modules.on_graph_changed(Arc::new(move || {
                if let Some(watches) = watches.upgrade() {
                    watches.sync();
                }
            }))
        };
        let timer = {
            let watches = watches.clone();
            tokio::spawn(async move {
                let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + interval, interval);
                loop {
                    tick.tick().await;
                    watches.poll();
                }
            })
        };
        ctx.effect(move || {
            unsubscribe();
            timer.abort();
            watches.clear();
        })?;
        // `ctx.plugin(PluginEvents)`: the service and its followers.
        let events = PluginEvents::new(modules);
        let detach = events.attach();
        ctx.effect(detach)?;
        ctx.provide(PLUGIN_EVENTS_SERVICE, events, None)?;
        Ok(())
    }
}

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| Arc::new(ClientHmrPlugin) as Arc<dyn Plugin>)
}
