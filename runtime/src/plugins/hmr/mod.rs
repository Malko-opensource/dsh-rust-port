//! `@deepseek-ai/dsh-hmr` (packages/boot/hmr, pinned 841f76d): the `hmr`
//! service. Profile configuration changes (the profile manifest's bundle
//! list, the profile and home patches, every `--patch` overlay) and caller
//! mutations (Plugin Manager, Config Editor) share one queue,
//! [`Hmr::run_exclusive`]; profile watches recompose the running profile
//! through [`Hmr::reconcile_profile`] once the application is ready.
//!
//! What the port keeps and what it cannot:
//! - The queue (nesting rejected, disposal rejects later work, a failure does
//!   not block the next operation), the readiness barrier, the exact
//!   configuration watches (watch_config.rs), the profile refresh decision
//!   (a manifest notification recomposes only when `dsh.profile.bundles`
//!   changed; unchanged inputs do nothing; inputs advance only after a
//!   successful reconciliation) and the module-root notifications
//!   (`hmr/change`) are ported as written.
//! - Recomposition itself is app-boot's `recomposeProfile` applied to the
//!   live Loader. The plugin reaches it through the [`Recomposer`] service
//!   ([`RECOMPOSER_SERVICE`]) and requires it: without a live recomposer the
//!   plugin stays pending and provides no `hmr`, so every consumer keeps its
//!   truthful no-HMR branch (restart required).
//! - Module replacement needs Node's module caches. Native plugins are
//!   compiled in and JavaScript plugins run in the js host's own Node child,
//!   so no module is ever replaced: changed modules stay pending, and when the
//!   recomposer reports no inspectable module cache every reconciliation
//!   reports `restartReason: 'module-comparison'`, as the original's packed
//!   worker loader does. `hmr/reload` is never emitted and `getLinked()`
//!   answers `[]` (index.ts `esmJob` without a cache).
pub mod glob;
pub mod live;
pub mod module_files;
pub mod urls;
pub mod watch_config;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{BoxFuture, Context, Event, Invocation, ServiceBridge};
use module_files::ModuleFiles;
use urls::{canonical_path, node_error, path_to_file_url, resolve};
use watch_config::{ExactWatch, Refresh, WatchOptions};

pub const PACKAGE: &str = "@deepseek-ai/dsh-hmr";
/// The service key (`ctx.hmr`).
pub const SERVICE: &str = "hmr";
/// The live recomposition the plugin requires (see [`Recomposer`]).
pub const RECOMPOSER_SERVICE: &str = "profileRecomposer";
/// The launcher's readiness service (`ctx.appReady`).
pub const APP_READY_SERVICE: &str = "appReady";
/// app-boot's `PROFILE_PATCH_FILENAME`.
const PROFILE_PATCH_FILENAME: &str = "cordis.patch.yml";

/// `hmr/change`: a watched file has no module or configuration handler.
/// The listener receives the canonical file URL.
pub struct HmrChange;
impl Event for HmrChange {
    const NAME: &'static str = "hmr/change";
    type Listener = dyn Fn(&str) + Send + Sync;
}

/// The plugin configuration (`Hmr.Config`): Chokidar options pass through.
#[derive(Clone, Debug, PartialEq)]
pub struct HmrConfig {
    pub base: Option<String>,
    pub root: Vec<String>,
    pub ignored: Vec<String>,
    pub debounce: u64,
    /// The whole object, with Chokidar options such as `awaitWriteFinish`.
    pub raw: Value,
}

fn strings(value: Option<&Value>, field: &str, default: &[&str]) -> Result<Vec<String>, String> {
    match value {
        None | Some(Value::Null) => Ok(default.iter().map(|s| (*s).to_owned()).collect()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                // `z.array(String)` coerces through String().
                Value::String(text) => Ok(text.clone()),
                Value::Number(number) => Ok(number.to_string()),
                Value::Bool(flag) => Ok(flag.to_string()),
                other => Err(format!("expected string but got {other} at {field}")),
            })
            .collect(),
        Some(other) => Err(format!("expected array but got {other} at {field}")),
    }
}

impl HmrConfig {
    /// Validate as `Hmr.Config` does (schemastery defaults included).
    pub fn parse(config: Value) -> Result<Self, String> {
        let config = match config {
            Value::Null => json!({}),
            Value::Object(_) => config,
            other => return Err(format!("expected object but got {other}")),
        };
        let base = match config.get("base") {
            None | Some(Value::Null) => None,
            Some(Value::String(base)) => Some(base.clone()),
            Some(other) => return Err(format!("expected string but got {other} at base")),
        };
        let root = strings(config.get("root"), "root", &["."])?;
        let ignored = strings(config.get("ignored"), "ignored", &["**/node_modules", "**/.*", "cache", "data"])?;
        let debounce = match config.get("debounce") {
            None | Some(Value::Null) => 100,
            Some(value) => match value.as_f64() {
                Some(number) if number >= 0.0 && number.fract() == 0.0 => number as u64,
                _ => return Err(format!("expected nonnegative integer but got {value} at debounce")),
            },
        };
        Ok(Self { base, root, ignored, debounce, raw: config })
    }
}

/// The launcher's readiness service: `onReady(listener)` returns the
/// unsubscriber. Provide it as `Arc<AppReadyService>` under [`APP_READY_SERVICE`].
pub trait AppReady: Send + Sync {
    fn on_ready(&self, listener: Box<dyn FnOnce() + Send>) -> Box<dyn FnOnce() + Send>;
}
pub struct AppReadyService(pub Arc<dyn AppReady>);

/// The data-only `profileContext` HMR reads (app-boot `ProfileContext`),
/// taken from the service bridge's projection.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileFacts {
    pub dir: PathBuf,
    pub patch_path: PathBuf,
    pub home: PathBuf,
    pub overlay_paths: Vec<PathBuf>,
    pub started_bundles: Value,
}

impl ProfileFacts {
    /// Read `{ dir, patchPath, home, overlayPaths, startedBundles }`.
    pub fn from_projection(value: &Value) -> Result<Self, String> {
        let path = |field: &str| {
            value
                .get(field)
                .and_then(Value::as_str)
                .map(PathBuf::from)
                .ok_or_else(|| format!("profileContext.{field} must be a path"))
        };
        let overlay_paths = match value.get("overlayPaths") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(PathBuf::from).collect(),
            Some(_) => return Err("profileContext.overlayPaths must be a list".into()),
        };
        Ok(Self {
            dir: path("dir")?,
            patch_path: path("patchPath")?,
            home: path("home")?,
            overlay_paths,
            started_bundles: value.get("startedBundles").cloned().unwrap_or_else(|| json!([])),
        })
    }
}

/// The profile layers a [`Recomposer`] read, opaque to HMR.
pub struct Prepared(pub Box<dyn std::any::Any + Send>);

/// app-boot `recomposeProfile()`'s outcome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recomposition {
    /// Diagnostics for Loader entries left inactive.
    pub warnings: Vec<String>,
    /// `package-moved` when the runtime resolution cannot publish.
    pub restart_reason: Option<String>,
}

/// Live profile recomposition, supplied by the owner of the running Loader
/// (app-boot / plugin_host loader). HMR's `reconcileProfile()` calls, in
/// order: [`Recomposer::prepare`] (index.ts:938-946: snapshot the active
/// Loader entries, then `readProfilePatches('dsh', profile)`; an error stops
/// the reconciliation before anything changes), [`Recomposer::loaded_modules`]
/// for the module comparison, then [`Recomposer::recompose`] (index.ts:983,
/// `recomposeProfile(root, patches, 'dsh', { requiredIds, running })`).
/// Provide it as `Arc<RecomposerService>` under [`RECOMPOSER_SERVICE`].
pub trait Recomposer: Send + Sync {
    fn prepare(&self, profile: &ProfileFacts) -> Result<Prepared, String>;
    /// `file:` URLs of the loaded modules (Node's ES module and CommonJS
    /// caches); `None` when the runtime keeps no inspectable module cache,
    /// which makes every reconciliation report `module-comparison`.
    fn loaded_modules(&self) -> Option<Vec<String>> {
        None
    }
    fn recompose(&self, prepared: Prepared, required_ids: Vec<String>) -> BoxFuture<'static, Result<Recomposition, String>>;
}
pub struct RecomposerService(pub Arc<dyn Recomposer>);

/// A changed module that loads only after a restart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingModule {
    pub url: String,
    pub reason: String,
}

/// Outcome of [`Hmr::reconcile_profile`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileReconciliation {
    pub warnings: Vec<String>,
    pub pending: Vec<PendingModule>,
    /// `module-comparison` or `package-moved`.
    pub restart_reason: Option<String>,
}

/// Queue refusals, with the original's messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HmrError {
    Nested,
    Disposed,
}

impl std::fmt::Display for HmrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            HmrError::Nested => "HMR transactions cannot be nested",
            HmrError::Disposed => "HMR is disposed",
        })
    }
}

impl From<HmrError> for String {
    fn from(error: HmrError) -> Self {
        error.to_string()
    }
}

tokio::task_local! {
    /// `executing` (AsyncLocalStorage): set while a queued operation runs.
    static EXECUTING: bool;
}

fn executing() -> bool {
    EXECUTING.try_with(|executing| *executing).unwrap_or(false)
}

/// The running operation's async context. The original's `executing`
/// AsyncLocalStorage follows every continuation of the operation, including
/// disposers Cordis runs for a fiber the operation unloads. A tokio
/// task-local stays on one task, so the operation also runs under an
/// [`Invocation`] (the caller's, or a fresh one when it has none), which
/// plugin_host carries into spawned continuations and fiber cleanups; code
/// running under that invocation while the operation runs counts as inside
/// it.
#[derive(Clone, Copy)]
struct Transaction {
    invocation: Invocation,
    /// The invocation was created for this operation (the caller had none),
    /// so only the operation's own continuations carry it.
    own: bool,
}

/// Clears the running transaction when the operation ends or is dropped.
struct TransactionGuard<'a>(&'a Mutex<Option<Transaction>>);

impl Drop for TransactionGuard<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = None;
    }
}

/// Where HMR's log lines go (`ctx.logger`).
#[derive(Clone)]
pub struct Log {
    pub warn: Arc<dyn Fn(String) + Send + Sync>,
    pub info: Arc<dyn Fn(String) + Send + Sync>,
}

/// Node's `%o` rendering of a list of strings or pending modules.
fn inspect_list(items: &[String]) -> String {
    let mut parts: Vec<String> = items.to_vec();
    parts.push(format!("[length]: {}", items.len()));
    format!("[ {} ]", parts.join(", "))
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

struct Inner {
    base_dir: PathBuf,
    config: HmrConfig,
    log: Log,
    /// The queue tail (`operations`): `true` once the last operation settled.
    tail: Mutex<tokio::sync::watch::Receiver<bool>>,
    closing: AtomicBool,
    /// `applicationReady`: `None` until readiness or disposal decides it.
    ready: tokio::sync::watch::Sender<Option<bool>>,
    config_paths: Mutex<HashSet<PathBuf>>,
    registrations: Arc<Mutex<HashSet<PathBuf>>>,
    files: Mutex<ModuleFiles>,
    profile: Option<ProfileFacts>,
    recomposer: Option<Arc<dyn Recomposer>>,
    emit_change: Arc<dyn Fn(&str) + Send + Sync>,
    module_watch: Mutex<Option<tokio::task::JoinHandle<()>>>,
    /// The operation `run_exclusive` is running, if any.
    transaction: Mutex<Option<Transaction>>,
}

impl Inner {
    fn running_under_current(&self) -> Option<Transaction> {
        let current = Invocation::current()?;
        self.transaction.lock().unwrap().filter(|transaction| transaction.invocation == current)
    }

    /// `executing.getStore() === true`, sampled now: on the operation's task
    /// or in a continuation that carries its invocation (a disposer of a fiber
    /// the operation unloads included).
    fn in_transaction(&self) -> bool {
        executing() || self.running_under_current().is_some()
    }

    /// Whether a new `run_exclusive` call is nested. A continuation that
    /// shares an invocation the caller already had is not told apart from
    /// unrelated work of that caller, so only the operation's own task, or a
    /// continuation of an invocation created for the operation, counts.
    fn nested(&self) -> bool {
        executing() || self.running_under_current().is_some_and(|transaction| transaction.own)
    }
}

/// The `hmr` service. Cloning shares the instance.
#[derive(Clone)]
pub struct Hmr {
    inner: Arc<Inner>,
}

/// What [`Hmr::new`] needs from its owner.
pub struct HmrParts {
    pub base_dir: PathBuf,
    pub config: HmrConfig,
    pub log: Log,
    pub profile: Option<ProfileFacts>,
    pub recomposer: Option<Arc<dyn Recomposer>>,
    /// Dispatch `hmr/change` to the owner's listeners.
    pub emit_change: Arc<dyn Fn(&str) + Send + Sync>,
}

/// A configuration watch registered through [`Hmr::watch_config`].
pub struct ConfigWatch {
    watch: Mutex<Option<ExactWatch>>,
    paths: Vec<PathBuf>,
    inner: Arc<Inner>,
}

impl ConfigWatch {
    /// Close at once without waiting for a running refresh (rolling back a
    /// registration whose startup failed).
    fn release_now(&self) {
        if let Some(watch) = self.watch.lock().unwrap().take() {
            watch.close_now();
            let mut registered = self.inner.config_paths.lock().unwrap();
            for path in &self.paths {
                registered.remove(path);
            }
        }
    }

    /// Close this registration and wait for its pending refresh (unless
    /// called from inside a queued operation). Idempotent.
    pub fn dispose(&self) -> impl Future<Output = ()> + Send + 'static {
        let in_transaction = self.inner.in_transaction();
        let watch = self.watch.lock().unwrap().take();
        let paths = self.paths.clone();
        let inner = self.inner.clone();
        async move {
            let Some(watch) = watch else { return };
            watch.close(in_transaction).await;
            let mut registered = inner.config_paths.lock().unwrap();
            for path in &paths {
                registered.remove(path);
            }
        }
    }
}

impl Hmr {
    pub fn new(parts: HmrParts) -> Self {
        let (done, tail) = tokio::sync::watch::channel(true);
        drop(done);
        let ready = tokio::sync::watch::channel(if parts.profile.is_some() { None } else { Some(true) }).0;
        Self {
            inner: Arc::new(Inner {
                base_dir: parts.base_dir,
                config: parts.config,
                log: parts.log,
                tail: Mutex::new(tail),
                closing: AtomicBool::new(false),
                ready,
                config_paths: Mutex::default(),
                registrations: Arc::default(),
                files: Mutex::new(ModuleFiles::default()),
                profile: parts.profile,
                recomposer: parts.recomposer,
                emit_change: parts.emit_change,
                module_watch: Mutex::default(),
                transaction: Mutex::default(),
            }),
        }
    }

    /// Absolute base directory used to resolve module watch roots.
    pub fn base_dir(&self) -> &Path {
        &self.inner.base_dir
    }

    pub fn config(&self) -> &HmrConfig {
        &self.inner.config
    }

    /// Omit internal HMR frames from module import diagnostics: none here.
    pub fn get_outer_stack(&self) -> Vec<String> {
        Vec::new()
    }

    /// Direct module dependency URLs: the port keeps no Node module cache.
    pub async fn get_linked(&self, _url: &str) -> Vec<String> {
        Vec::new()
    }

    /// Serialize a caller-owned mutation with every automatic reload path.
    /// The queue position is taken when this is called; a call from inside a
    /// queued operation fails with "HMR transactions cannot be nested", and an
    /// operation that starts after disposal with "HMR is disposed". A failed
    /// operation does not block the next one.
    pub fn run_exclusive<F, Fut, T, E>(&self, operation: F) -> impl Future<Output = Result<T, E>>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
        E: From<HmrError>,
    {
        let ticket = if self.inner.nested() {
            None
        } else {
            let (done, next) = tokio::sync::watch::channel(false);
            let previous = std::mem::replace(&mut *self.inner.tail.lock().unwrap(), next);
            Some((previous, done))
        };
        let inner = self.inner.clone();
        async move {
            let Some((mut previous, done)) = ticket else {
                return Err(HmrError::Nested.into());
            };
            let _ = previous.wait_for(|settled| *settled).await;
            let result = if inner.closing.load(Ordering::SeqCst) {
                Err(HmrError::Disposed.into())
            } else {
                let transaction = match Invocation::current() {
                    Some(invocation) => Transaction { invocation, own: false },
                    None => Transaction { invocation: Invocation::fresh(), own: true },
                };
                *inner.transaction.lock().unwrap() = Some(transaction);
                let _running = TransactionGuard(&inner.transaction);
                transaction.invocation.scope(EXECUTING.scope(true, operation())).await
            };
            let _ = done.send(true);
            result
        }
    }

    /// `runReload()`: queue `operation` and run it once the application is
    /// ready; it is skipped when the application exits first.
    fn run_reload(&self, operation: Refresh) -> BoxFuture<'static, Result<(), String>> {
        let mut ready = self.inner.ready.subscribe();
        let inner = self.inner.clone();
        Box::pin(self.run_exclusive(move || async move {
            let closing = &inner.closing;
            let started = match ready.wait_for(Option::is_some).await {
                Ok(value) => value.unwrap_or(false),
                Err(_) => false,
            };
            // A reload released after the unload began is skipped (ask B6):
            // the original's continuation would recompose a root whose
            // fibers are unloading (cordis refuses them, INACTIVE_EFFECT).
            if started && !closing.load(Ordering::SeqCst) {
                operation().await
            } else {
                Ok(())
            }
        }))
    }

    async fn application_ready(&self) -> bool {
        let mut ready = self.inner.ready.subscribe();
        let decided = ready.wait_for(Option::is_some).await.map(|value| value.unwrap_or(false));
        decided.unwrap_or(false)
    }

    /// Resolve `applicationReady` (first decision wins).
    fn decide_ready(&self, started: bool) {
        self.inner.ready.send_if_modified(|ready| {
            if ready.is_some() {
                return false;
            }
            *ready = Some(started);
            true
        });
    }

    /// Watch a configuration path through the same queue as module
    /// replacement. `refresh` rebuilds configuration from its current files.
    pub async fn watch_config(&self, filename: &Path, refresh: Refresh) -> Result<ConfigWatch, String> {
        self.watch_config_now(filename, refresh)
    }

    /// [`Hmr::watch_config`] for synchronous callers: the polling watcher is
    /// ready when it returns.
    pub fn watch_config_now(&self, filename: &Path, refresh: Refresh) -> Result<ConfigWatch, String> {
        let paths = vec![resolve(filename), canonical_path(filename)?];
        {
            let mut registered = self.inner.config_paths.lock().unwrap();
            if paths.iter().any(|path| registered.contains(path)) {
                return Err(format!("config path already registered: {}", filename.display()));
            }
            registered.extend(paths.iter().cloned());
        }
        let this = self.clone();
        let queued: Refresh = Arc::new(move || this.run_reload(refresh.clone()));
        let warn = self.inner.log.warn.clone();
        let started = ExactWatch::start(
            filename,
            WatchOptions::from_config(&self.inner.config.raw),
            queued,
            warn,
            self.inner.registrations.clone(),
        );
        match started {
            Ok(watch) => Ok(ConfigWatch { watch: Mutex::new(Some(watch)), paths, inner: self.inner.clone() }),
            Err(error) => {
                let mut registered = self.inner.config_paths.lock().unwrap();
                for path in &paths {
                    registered.remove(path);
                }
                Err(error)
            }
        }
    }

    /// `contained()`: report a failed replacement step and keep the fallback.
    fn contained<T>(&self, step: &str, operation: impl FnOnce() -> Result<T, String>, fallback: T) -> T {
        match operation() {
            Ok(value) => value,
            Err(error) => {
                (self.inner.log.warn)(format!("{step} failed; module replacement was not completed"));
                (self.inner.log.warn)(error);
                fallback
            }
        }
    }

    /// Loaded `file:` modules below the given profile roots.
    fn profile_modules(&self, loaded: &[String], roots: &[String]) -> Vec<String> {
        loaded
            .iter()
            .filter(|url| url.starts_with("file:"))
            .filter(|url| {
                let Some(path) = urls::file_url_to_path(url) else { return false };
                let path = path.to_string_lossy();
                roots.iter().any(|root| path.starts_with(root.as_str()))
            })
            .cloned()
            .collect()
    }

    /// Recompose the profile from its manifest and patch files (callers run
    /// inside [`Hmr::run_exclusive`]). `required_ids`: entry ids whose
    /// inactive state is a failure even when it predates this call.
    pub async fn reconcile_profile(&self, required_ids: Vec<String>) -> Result<ProfileReconciliation, String> {
        if !self.inner.in_transaction() {
            return Err("HMR profile reconciliation must run inside runExclusive".into());
        }
        let Some(profile) = self.inner.profile.clone() else {
            return Err("HMR profile reconciliation requires profileContext".into());
        };
        let Some(recomposer) = self.inner.recomposer.clone() else {
            return Err("HMR profile reconciliation requires a live profile recomposer".into());
        };
        let prepared = recomposer.prepare(&profile)?;
        let compared_at = self.inner.files.lock().unwrap().now();
        let loaded = recomposer.loaded_modules();
        let unavailable = loaded.is_none();
        let loaded = loaded.unwrap_or_default();
        // A failed comparison keeps every record, so the next recomposition
        // compares the same modules again.
        let comparison = self.contained(
            "comparing loaded modules with disk",
            || {
                let roots = profile_roots(&profile.dir)?;
                let urls = self.profile_modules(&loaded, &roots);
                let comparison = self.inner.files.lock().unwrap().compare(&urls);
                Ok(Some((roots, urls, comparison)))
            },
            None,
        );
        // Changed modules stay stale until replaced; the port replaces none.
        let pending: Vec<PendingModule> = comparison
            .as_ref()
            .map(|(_, urls, comparison)| {
                urls.iter()
                    .filter(|url| comparison.stale.contains(*url))
                    .map(|url| PendingModule { url: url.clone(), reason: "module-comparison".into() })
                    .collect()
            })
            .unwrap_or_default();
        let result = recomposer.recompose(prepared, required_ids).await;
        if let Some((roots, _, comparison)) = &comparison {
            let retained: HashSet<String> = pending.iter().map(|module| module.url.clone()).collect();
            // The modules loaded now, after the recomposition (index.ts:990).
            let after = recomposer.loaded_modules().unwrap_or_default();
            let urls = self.profile_modules(&after, roots);
            self.inner.files.lock().unwrap().observe(&urls, Some(&comparison.seen), Some(&retained), Some(compared_at));
        }
        let result = result?;
        let restart_reason = if comparison.is_none() || unavailable {
            Some("module-comparison".to_owned())
        } else {
            result.restart_reason
        };
        Ok(ProfileReconciliation { warnings: result.warnings, pending, restart_reason })
    }

    /// Readiness: record the loaded modules, then release queued reloads.
    fn on_application_ready(&self) {
        if let (Some(profile), Some(recomposer)) = (&self.inner.profile, &self.inner.recomposer) {
            let loaded = recomposer.loaded_modules().unwrap_or_default();
            match profile_roots(&profile.dir) {
                Ok(roots) => {
                    let urls = self.profile_modules(&loaded, &roots);
                    self.inner.files.lock().unwrap().observe(&urls, None, None, None);
                }
                // Without a first record, modules are compared by
                // modification time against this instance's creation time.
                Err(error) => (self.inner.log.warn)(error),
            }
        }
        self.decide_ready(true);
    }

    /// The profile watches (index.ts:361-389): register every patch file and
    /// the manifest. Returns the registrations for the owner to dispose.
    fn watch_profile(&self) -> Result<Vec<ConfigWatch>, String> {
        let Some(profile) = self.inner.profile.clone() else { return Ok(Vec::new()) };
        let manifest_path = profile.dir.join("package.json");
        // A file named by several layers or repeated `--patch` options, under
        // any spelling, is watched and compared once.
        let mut canonical_files = HashSet::new();
        let mut patch_files = Vec::new();
        let candidates = [profile.patch_path.clone(), profile.home.join(PROFILE_PATCH_FILENAME)]
            .into_iter()
            .chain(profile.overlay_paths.iter().cloned());
        for filename in candidates {
            if canonical_files.insert(canonical_path(&filename)?) {
                patch_files.push(filename);
            }
        }
        let state = Arc::new(Mutex::new(RefreshState {
            last_inputs: None,
            last_bundles: profile.started_bundles.to_string(),
        }));
        let refresh = |manifest_only: bool| -> Refresh {
            let this = self.clone();
            let state = state.clone();
            let profile = profile.clone();
            let patch_files = patch_files.clone();
            Arc::new(move || {
                let this = this.clone();
                let state = state.clone();
                let profile = profile.clone();
                let patch_files = patch_files.clone();
                Box::pin(async move { this.refresh_profile(&profile, &patch_files, &state, manifest_only).await })
            })
        };
        let mut watches = Vec::new();
        let targets = patch_files.iter().map(|filename| (filename.clone(), false)).chain([(manifest_path, true)]);
        for (filename, manifest_only) in targets {
            match self.watch_config_now(&filename, refresh(manifest_only)) {
                Ok(watch) => watches.push(watch),
                Err(error) => {
                    for watch in &watches {
                        watch.release_now();
                    }
                    return Err(error);
                }
            }
        }
        Ok(watches)
    }

    /// `refresh(manifestOnly)` of index.ts:371-386.
    async fn refresh_profile(
        &self,
        profile: &ProfileFacts,
        patch_files: &[PathBuf],
        state: &Mutex<RefreshState>,
        manifest_only: bool,
    ) -> Result<(), String> {
        let manifest = read_profile_manifest(&profile.dir)?;
        let bundles = manifest
            .get("dsh")
            .and_then(|dsh| dsh.get("profile"))
            .and_then(|profile| profile.get("bundles"))
            .filter(|bundles| !bundles.is_null())
            .cloned()
            .unwrap_or_else(|| json!([]))
            .to_string();
        if manifest_only && state.lock().unwrap().last_bundles == bundles {
            return Ok(());
        }
        let mut inputs = vec![Value::String(bundles.clone())];
        for filename in patch_files {
            inputs.push(match std::fs::read(filename) {
                Ok(bytes) => Value::String(String::from_utf8_lossy(&bytes).into_owned()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Value::Null,
                Err(error) => return Err(urls::read_error(&error, filename)),
            });
        }
        let inputs = Value::Array(inputs).to_string();
        if state.lock().unwrap().last_inputs.as_deref() == Some(inputs.as_str()) {
            return Ok(());
        }
        let reconciliation = self.reconcile_profile(Vec::new()).await?;
        let warn = &self.inner.log.warn;
        if let Some(reason) = &reconciliation.restart_reason {
            warn(format!("restart required: {reason}"));
        }
        if !reconciliation.pending.is_empty() {
            let items: Vec<String> = reconciliation
                .pending
                .iter()
                .map(|module| format!("{{ url: {}, reason: {} }}", quote(&module.url), quote(&module.reason)))
                .collect();
            warn(format!(
                "changed modules keep running their previous code until a restart: {}",
                inspect_list(&items)
            ));
        }
        {
            let mut state = state.lock().unwrap();
            state.last_inputs = Some(inputs);
            state.last_bundles = bundles;
        }
        for diagnostic in reconciliation.warnings {
            warn(diagnostic);
        }
        Ok(())
    }

    /// Module-root watching (index.ts:391-462): changed files outside the
    /// configuration watches announce `hmr/change` after `debounce`.
    async fn watch_modules(&self) -> Result<(), String> {
        if let Some(plan) = self.module_watch_setup()? {
            self.start_module_watch(plan).await;
        }
        Ok(())
    }

    /// The synchronous part of module-root watching: log the roots and
    /// resolve the watch base (a missing base fails startup).
    fn module_watch_setup(&self) -> Result<Option<PathBuf>, String> {
        let config = &self.inner.config;
        let roots: Vec<String> = config.root.iter().map(|root| quote(root)).collect();
        if config.base.is_none() {
            (self.inner.log.info)(format!("watching {}", inspect_list(&roots)));
        } else {
            (self.inner.log.info)(format!("watching {} in {}", inspect_list(&roots), self.inner.base_dir.display()));
        }
        let watch_base_dir = urls::realpath(&self.inner.base_dir)
            .map_err(|error| node_error(&error, "realpath", &self.inner.base_dir))?;
        Ok((!config.root.is_empty()).then_some(watch_base_dir))
    }

    /// Scan the module roots once, then poll them.
    async fn start_module_watch(&self, watch_base_dir: PathBuf) {
        let config = &self.inner.config;
        let ignored = Arc::new(glob::Ignored::new(&config.ignored));
        let roots: Vec<PathBuf> = config.root.iter().map(|root| resolve(&watch_base_dir.join(root))).collect();
        let interval = WatchOptions::from_config(&config.raw).interval.max(Duration::from_millis(1));
        let debounce = Duration::from_millis(config.debounce);
        let initial = scan_tree(roots.clone(), watch_base_dir.clone(), ignored.clone()).await;
        let this = self.clone();
        let task = tokio::spawn(async move {
            let mut previous = initial;
            let changed: Arc<Mutex<indexmap::IndexSet<PathBuf>>> = Arc::default();
            let mut generation: u64 = 0;
            let generation_cell = Arc::new(std::sync::atomic::AtomicU64::new(0));
            loop {
                tokio::time::sleep(interval).await;
                let current = scan_tree(roots.clone(), watch_base_dir.clone(), ignored.clone()).await;
                let mut any = false;
                let mut found: Vec<&PathBuf> = current
                    .iter()
                    .filter(|(path, stat)| previous.get(*path).is_some_and(|before| before != *stat))
                    .map(|(path, _)| path)
                    .collect();
                found.sort();
                for path in found {
                    changed.lock().unwrap().insert(path.clone());
                    any = true;
                }
                previous = current;
                if !any {
                    continue;
                }
                // `ctx.debounce(dispatch, debounce)`: the last call wins.
                generation += 1;
                generation_cell.store(generation, Ordering::SeqCst);
                let this = this.clone();
                let changed = changed.clone();
                let cell = generation_cell.clone();
                let watch_base_dir = watch_base_dir.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(debounce).await;
                    if cell.load(Ordering::SeqCst) != generation {
                        return;
                    }
                    this.dispatch_modules(changed, watch_base_dir).await;
                });
            }
        });
        *self.inner.module_watch.lock().unwrap() = Some(task);
    }

    /// The debounced module dispatch: in the port no file is a cached module
    /// or an Include source, so every unclaimed change is `hmr/change`.
    async fn dispatch_modules(&self, changed: Arc<Mutex<indexmap::IndexSet<PathBuf>>>, watch_base_dir: PathBuf) {
        let this = self.clone();
        let outcome: Result<(), String> = self
            .run_exclusive(move || async move {
                if !this.application_ready().await {
                    return Ok(());
                }
                let batch: Vec<PathBuf> = std::mem::take(&mut *changed.lock().unwrap()).into_iter().collect();
                for path in batch {
                    let relative = path.strip_prefix(&watch_base_dir).unwrap_or(&path).to_path_buf();
                    let filename = canonical_path(&resolve(&watch_base_dir.join(&relative)))?;
                    let configured = resolve(&this.inner.base_dir.join(&relative));
                    {
                        let registered = this.inner.config_paths.lock().unwrap();
                        if registered.contains(&filename) || registered.contains(&configured) {
                            continue;
                        }
                    }
                    let is_manifest = filename.file_name().is_some_and(|name| name == "package.json")
                        && !filename.components().any(|part| part.as_os_str() == "node_modules");
                    if is_manifest {
                        // Package configuration caches are Node's; nothing to expire.
                        continue;
                    }
                    (this.inner.emit_change)(&path_to_file_url(&filename));
                }
                Ok(())
            })
            .await;
        if let Err(error) = outcome {
            (self.inner.log.warn)(error);
        }
    }

    /// The init disposer (index.ts:343-349): refuse later operations, close
    /// the module watcher and, unless disposed from inside an operation, wait
    /// for the queue.
    fn close(&self) -> impl Future<Output = ()> + Send + 'static {
        let in_transaction = self.inner.in_transaction();
        let inner = self.inner.clone();
        async move {
            inner.closing.store(true, Ordering::SeqCst);
            if let Some(task) = inner.module_watch.lock().unwrap().take() {
                task.abort();
            }
            if !in_transaction {
                let mut tail = inner.tail.lock().unwrap().clone();
                let _ = tail.wait_for(|settled| *settled).await;
            }
        }
    }
}

struct RefreshState {
    last_inputs: Option<String>,
    last_bundles: String,
}

/// app-boot `readProfileManifest('dsh', dir)`.
fn read_profile_manifest(dir: &Path) -> Result<Value, String> {
    let path = dir.join("package.json");
    let raw = std::fs::read(&path).map_err(|error| {
        format!("dsh: failed to read profile manifest {}: Error: {}", path.display(), node_error(&error, "open", &path))
    })?;
    let parsed: Value = serde_json::from_slice(&raw).map_err(|error| error.to_string())?;
    if !parsed.is_object() {
        return Err(format!("dsh: profile manifest {} must hold a JSON object", path.display()));
    }
    Ok(parsed)
}

/// Real directories, with a trailing separator, of the profile and of the
/// targets its linked packages point to (index.ts `profileRoots`).
fn profile_roots(dir: &Path) -> Result<Vec<String>, String> {
    let real = urls::realpath(dir).map_err(|error| node_error(&error, "realpath", dir))?;
    let modules = real.join("node_modules");
    let mut packages = Vec::new();
    if modules.exists() {
        let names = std::fs::read_dir(&modules).map_err(|error| urls::scandir_error(&error, &modules))?;
        for name in names {
            let name = name.map_err(|error| urls::scandir_error(&error, &modules))?.file_name();
            let path = modules.join(&name);
            if name.to_string_lossy().starts_with('@') {
                let scoped = std::fs::read_dir(&path).map_err(|error| urls::scandir_error(&error, &path))?;
                for child in scoped {
                    packages.push(path.join(child.map_err(|error| urls::scandir_error(&error, &path))?.file_name()));
                }
            } else {
                packages.push(path);
            }
        }
    }
    let mut roots: Vec<String> = Vec::new();
    let mut add = |path: &Path| -> Result<(), String> {
        let real = urls::realpath(path).map_err(|error| node_error(&error, "realpath", path))?;
        let root = format!("{}{}", real.display(), std::path::MAIN_SEPARATOR);
        if !roots.contains(&root) {
            roots.push(root);
        }
        Ok(())
    };
    add(dir)?;
    for package in packages {
        let link = std::fs::symlink_metadata(&package).map_err(|error| node_error(&error, "lstat", &package))?;
        if link.file_type().is_symlink() && package.exists() {
            add(&package)?;
        }
    }
    Ok(roots)
}

/// `(inode, size, mtime)`: `fs.watchFile` reports an inode change too.
type TreeStat = (u64, u64, i128);

/// One scan of the module roots (Chokidar polling over `root`), off the
/// runtime thread: every file not ignored, with its size and mtime.
async fn scan_tree(
    roots: Vec<PathBuf>,
    base: PathBuf,
    ignored: Arc<glob::Ignored>,
) -> HashMap<PathBuf, TreeStat> {
    crate::offthread::blocking(move || {
        let mut out = HashMap::new();
        let mut visited = HashSet::new();
        let mut stack: Vec<PathBuf> = roots;
        while let Some(path) = stack.pop() {
            let relative = path.strip_prefix(&base).map(Path::to_path_buf).unwrap_or_else(|_| path.clone());
            if !relative.as_os_str().is_empty() && ignored.is_match(&relative.to_string_lossy()) {
                continue;
            }
            let Ok(metadata) = std::fs::metadata(&path) else { continue };
            if metadata.is_dir() {
                let real = urls::realpath(&path).unwrap_or_else(|_| path.clone());
                if !visited.insert(real) {
                    continue;
                }
                if let Ok(entries) = std::fs::read_dir(&path) {
                    for entry in entries.flatten() {
                        stack.push(entry.path());
                    }
                }
            } else {
                #[cfg(unix)]
                let mtime = {
                    use std::os::unix::fs::MetadataExt;
                    metadata.mtime() as i128 * 1_000_000_000 + metadata.mtime_nsec() as i128
                };
                #[cfg(not(unix))]
                let mtime = metadata
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |elapsed| elapsed.as_nanos() as i128);
                #[cfg(unix)]
                let ino = std::os::unix::fs::MetadataExt::ino(&metadata);
                #[cfg(not(unix))]
                let ino = 0;
                out.insert(path, (ino, metadata.len(), mtime));
            }
        }
        out
    })
    .await
}

/// `ctx.hmr` for `!!js` expressions: `{ baseDir, config }`.
struct HmrBridge {
    base_dir: PathBuf,
    config: Value,
}

impl ServiceBridge for HmrBridge {
    fn project(&self) -> Option<Value> {
        Some(json!({ "baseDir": self.base_dir.to_string_lossy(), "config": self.config }))
    }
}

/// `fileURLToPath(new URL(config.base || '.', ctx.baseUrl))`.
fn base_dir_of(base_url: Option<&str>, base: Option<&str>, cwd: &str) -> Result<PathBuf, String> {
    let relative = base.filter(|base| !base.is_empty()).unwrap_or(".");
    let Some(base_url) = base_url else {
        return Ok(resolve(&Path::new(cwd).join(relative)));
    };
    let url = url::Url::parse(base_url).map_err(|error| error.to_string())?;
    let joined = url.join(relative).map_err(|error| error.to_string())?;
    if joined.scheme() != "file" {
        return Err(format!("The URL must be of scheme file: {joined}"));
    }
    joined.to_file_path().map_err(|()| {
        if cfg!(windows) {
            // win32 `fileURLToPath` refuses a file URL without a drive or host.
            "File URL path must be absolute".to_owned()
        } else {
            format!("The URL must be of scheme file: {joined}")
        }
    })
}

/// The plugin (`export default Hmr`).
pub struct HmrPlugin;

impl Plugin for HmrPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }

    fn inject(&self) -> Inject {
        Inject::required(&["loader", RECOMPOSER_SERVICE])
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = HmrConfig::parse(config)?;
        let base_dir = base_dir_of(ctx.base_url(), config.base.as_deref(), &ctx.facts().cwd)?;
        let profile = match ctx.bridge("profileContext") {
            Some(bridge) => Some(ProfileFacts::from_projection(&bridge.project().unwrap_or(Value::Null))?),
            None if ctx.has("profileContext") => {
                return Err("profileContext.dir must be a path".into());
            }
            None => None,
        };
        let app_ready = match profile {
            Some(_) => Some(
                ctx.get::<AppReadyService>(APP_READY_SERVICE)
                    .ok_or("Profile HMR requires application readiness")?,
            ),
            None => None,
        };
        let recomposer = ctx.get::<RecomposerService>(RECOMPOSER_SERVICE).map(|service| service.0.clone());
        let warn_ctx = ctx.for_fiber(ctx.fiber().clone());
        let info_label = ctx.fiber().label();
        let emit_ctx = ctx.for_fiber(ctx.fiber().clone());
        let hmr = Hmr::new(HmrParts {
            base_dir,
            config,
            log: Log {
                warn: Arc::new(move |message| warn_ctx.warn(message)),
                info: Arc::new(move |message| eprintln!("dsh: [{info_label}] {message}")),
            },
            profile,
            recomposer,
            emit_change: Arc::new(move |url| {
                for listener in emit_ctx.listeners::<HmrChange>() {
                    listener(url);
                }
            }),
        });
        // Disposers run newest first: the queue closes last (index.ts:343).
        {
            let hmr = hmr.clone();
            ctx.effect_async(move || Box::pin(hmr.close()))?;
        }
        if let Some(ready) = app_ready {
            let hmr_ready = hmr.clone();
            let unsubscribe = ready.0.on_ready(Box::new(move || hmr_ready.on_application_ready()));
            let hmr = hmr.clone();
            ctx.effect(move || {
                unsubscribe();
                hmr.decide_ready(false);
            })?;
        }
        // A failed profile or module watch fails activation, as a rejected
        // `Service.init` does.
        for watch in hmr.watch_profile()? {
            let watch = Arc::new(watch);
            let disposer = watch.clone();
            if let Err(error) = ctx.effect_async(move || Box::pin(disposer.dispose())) {
                watch.release_now();
                return Err(error);
            }
        }
        // Cordis starts every disposer of the fiber at once (fiber.ts
        // `_unload`: Promise.all), so `closing = true` and the readiness
        // decision of a never-ready application land before the watch
        // disposers wait for their refresh. The port runs disposers newest
        // first and waits for each asynchronous one (ask 34), so this
        // newest disposer does it first (ask B6: an unload before
        // `appReady` no longer hangs on a queued reload).
        {
            let hmr = hmr.clone();
            ctx.effect(move || {
                hmr.inner.closing.store(true, Ordering::SeqCst);
                hmr.decide_ready(false);
            })?;
        }
        let bridge = HmrBridge { base_dir: hmr.base_dir().to_path_buf(), config: hmr.config().raw.clone() };
        let Some(watch_base_dir) = hmr.module_watch_setup()? else {
            ctx.provide(SERVICE, Arc::new(hmr), Some(Arc::new(bridge)))?;
            return Ok(());
        };
        let owner = ctx.for_fiber(ctx.fiber().clone());
        crate::plugin_host::Invocation::spawn(async move {
            // The service appears once the first scan (Chokidar's `ready`) is done.
            hmr.start_module_watch(watch_base_dir).await;
            if hmr.inner.closing.load(Ordering::SeqCst) {
                // Disposed during startup: the closing disposer already ran.
                if let Some(task) = hmr.inner.module_watch.lock().unwrap().take() {
                    task.abort();
                }
                return;
            }
            if let Err(error) = owner.provide(SERVICE, Arc::new(hmr.clone()), Some(Arc::new(bridge))) {
                // The fiber unloaded during startup.
                let _ = error;
            }
        });
        Ok(())
    }
}

/// The catalog entry for `@deepseek-ai/dsh-hmr`.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| Arc::new(HmrPlugin) as Arc<dyn Plugin>)
}
