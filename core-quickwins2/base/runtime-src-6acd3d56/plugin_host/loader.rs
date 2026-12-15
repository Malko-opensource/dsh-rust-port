//! Mount a composed profile tree (vendor/loader config/entry.ts, group.ts,
//! isolate.ts).
//!
//! Each row keeps its id, its scope and its raw configuration. A `disabled`
//! guard evaluates against the entry context when the entry mounts; a guard
//! that fails to evaluate fails the entry instead of enabling it. A group
//! row mounts its children below the same context. Every other row resolves
//! its plugin through the [`Catalog`] and starts as a child fiber, which
//! interpolates its configuration when its injections resolve.
use super::context::{Context, Scope};
use super::expr;
use super::fiber::{ConfigUpdate, Fiber, FiberState, Plugin};
use super::BoxFuture;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Resolve a row's module specifier to a plugin runtime.
pub trait Catalog: Send + Sync {
    fn resolve(&self, ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String>;
}

/// Problems found while mounting; activation failures are reported by the
/// fibers themselves and by [`super::Root::diagnostics`].
#[derive(Default)]
pub struct MountReport {
    pub errors: Vec<String>,
    /// Rows whose package has no runtime in this build.
    pub unsupported: Vec<String>,
    /// Every row of the tree, disabled ones included, in tree order (ask 53).
    pub entries: Vec<MountedEntry>,
}

impl std::fmt::Debug for MountReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MountReport")
            .field("errors", &self.errors)
            .field("unsupported", &self.unsupported)
            .field("entries", &self.entries.len())
            .finish()
    }
}

/// One Loader entry as mounted (`ctx.loader.entries()`): its row, effective
/// enablement and root fiber.
#[derive(Clone)]
pub struct MountedEntry {
    /// `include:<row id>`.
    pub id: String,
    /// The row's own options (`id`, `name`, `group`, `disabled`, `config`).
    pub options: Value,
    /// Enabled, with every ancestor group enabled too.
    pub enabled: bool,
    /// The entry's root fiber, when it started one.
    pub fiber: Option<Arc<Fiber>>,
    pub base_url: Option<String>,
    /// The entry id of the tree carrying this entry: `include` for the
    /// profile's include tree, the group's entry id inside a group.
    pub tree_entry_id: Option<String>,
}

impl MountedEntry {
    /// `pending`, `loading`, `active`, `failed`, `unloading`, or `None` once
    /// disposed (or without a fiber).
    pub fn phase(&self) -> Option<&'static str> {
        Some(match self.fiber.as_ref()?.state() {
            FiberState::Pending => "pending",
            FiberState::Loading => "loading",
            FiberState::Active => "active",
            FiberState::Failed => "failed",
            FiberState::Unloading => "unloading",
            FiberState::Disposed => return None,
        })
    }
}

fn row_label(row: &serde_json::Map<String, Value>) -> String {
    let id = row.get("id").and_then(Value::as_str).unwrap_or("?");
    match row.get("name").and_then(Value::as_str) {
        Some(name) => format!("{id} ({name})"),
        None => id.to_owned(),
    }
}

fn isolate_of(
    row: &serde_json::Map<String, Value>,
    id: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let Some(map) = row.get("isolate").filter(|value| !value.is_null()) else {
        return Ok(out);
    };
    let map = map.as_object().ok_or("isolate must be an object")?;
    for (service, label) in map {
        match label {
            Value::Bool(true) => {
                out.insert(service.clone(), format!("{service}#{id}"));
            }
            Value::String(label) => {
                out.insert(service.clone(), format!("{service}@{label}"));
            }
            Value::Null | Value::Bool(false) => {}
            other => {
                return Err(format!(
                    "isolate.{service} must be true or a label, not {other}"
                ))
            }
        }
    }
    Ok(out)
}

fn inject_of(row: &serde_json::Map<String, Value>) -> Vec<String> {
    match row.get("inject") {
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Some(Value::Object(map)) => map
            .iter()
            .filter(|(_, spec)| spec.get("required") != Some(&Value::Bool(false)))
            .map(|(name, _)| name.clone())
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the entry's `disabled` guard holds.
fn disabled(
    ctx: &Context,
    row: &serde_json::Map<String, Value>,
    base_url: Option<&str>,
) -> Result<bool, String> {
    let Some(guard) = row.get("disabled") else {
        return Ok(false);
    };
    if let Some(text) = expr::is_expression(guard) {
        return expr::evaluate_at(text, ctx, base_url)
            .map(|value| value.truthy())
            .map_err(|error| format!("disabled expression {text:?} failed: {error}"));
    }
    Ok(crate::profile_tree::truthy(Some(guard)))
}

/// Mount `rows` below `ctx`; `base_url` is the root configuration's URL.
pub fn mount(
    ctx: &Context,
    rows: &[Value],
    catalog: &dyn Catalog,
    base_url: Option<&str>,
    report: &mut MountReport,
) {
    mount_tree(ctx, rows, catalog, base_url, report, "include");
}

/// One row per id within a group's list, as the original's loader keeps
/// one entry per id (`EntryGroup.update` keys the rows by id, then
/// `create` replaces the options of the entry already stored under it):
/// a later row with the same id takes the place of the first one and its
/// options win. Rows without a string id stay distinct.
fn unique_rows(rows: &[Value]) -> Vec<Value> {
    let mut unique: Vec<Value> = Vec::with_capacity(rows.len());
    let mut positions: HashMap<&str, usize> = HashMap::new();
    for row in rows {
        match row.get("id").and_then(Value::as_str) {
            Some(id) => match positions.get(id) {
                Some(&at) => unique[at] = row.clone(),
                None => {
                    positions.insert(id, unique.len());
                    unique.push(row.clone());
                }
            },
            None => unique.push(row.clone()),
        }
    }
    unique
}

/// Record rows that do not mount (a disabled entry and its subtree).
fn record_disabled(rows: &[Value], base_url: Option<&str>, report: &mut MountReport, tree: &str) {
    for row in &unique_rows(rows) {
        let Some(map) = row.as_object() else { continue };
        let id = map.get("id").and_then(Value::as_str).unwrap_or_default();
        report.entries.push(MountedEntry {
            id: format!("include:{id}"),
            options: own_options(map),
            enabled: false,
            fiber: None,
            base_url: base_url.map(str::to_owned),
            tree_entry_id: Some(tree.to_owned()),
        });
        if crate::profile_tree::truthy(map.get("group")) {
            record_disabled(
                &children_of(map),
                base_url,
                report,
                &format!("include:{id}"),
            );
        }
    }
}

/// The row's own options: a group's children are their own entries.
fn own_options(map: &serde_json::Map<String, Value>) -> Value {
    let mut options = map.clone();
    if crate::profile_tree::truthy(map.get("group")) {
        options.remove("config");
    }
    Value::Object(options)
}

fn mount_tree(
    ctx: &Context,
    rows: &[Value],
    catalog: &dyn Catalog,
    base_url: Option<&str>,
    report: &mut MountReport,
    tree: &str,
) {
    crate::debug_assert_host_thread!();
    for row in &unique_rows(rows) {
        let Some(map) = row.as_object() else {
            report
                .errors
                .push(format!("entry must be an object: {row}"));
            continue;
        };
        let label = row_label(map);
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match disabled(ctx, map, base_url) {
            Ok(true) => {
                record_disabled(std::slice::from_ref(row), base_url, report, tree);
                continue;
            }
            Ok(false) => {}
            Err(error) => {
                report.errors.push(format!("{label}: {error}"));
                record_disabled(std::slice::from_ref(row), base_url, report, tree);
                continue;
            }
        }
        let entry_index = report.entries.len();
        report.entries.push(MountedEntry {
            id: format!("include:{id}"),
            options: own_options(map),
            enabled: true,
            fiber: None,
            base_url: base_url.map(str::to_owned),
            tree_entry_id: Some(tree.to_owned()),
        });
        let group_tree = format!("include:{id}");
        let isolate = match isolate_of(map, &id) {
            Ok(isolate) => isolate,
            Err(error) => {
                report.errors.push(format!("{label}: {error}"));
                continue;
            }
        };
        if crate::profile_tree::truthy(map.get("group")) {
            let children = children_of(map);
            if isolate.is_empty() {
                mount_tree(ctx, &children, catalog, base_url, report, &group_tree);
            } else {
                let group = Arc::new(Group);
                let scope = Scope {
                    entry_id: Some(id),
                    isolate,
                    base_url: base_url.map(str::to_owned),
                    ..Scope::default()
                };
                // Children of an isolated group mount below its own fiber.
                match ctx.plugin(group, Value::Null, scope) {
                    Ok(fiber) => {
                        report.entries[entry_index].fiber = Some(fiber.clone());
                        let child = ctx.for_fiber(fiber);
                        mount_tree(&child, &children, catalog, base_url, report, &group_tree);
                    }
                    Err(error) => report.errors.push(format!("{label}: {error}")),
                }
            }
            continue;
        }
        let Some(name) = map.get("name").and_then(Value::as_str) else {
            report.errors.push(format!("{label}: entry has no name"));
            continue;
        };
        let plugin = match catalog.resolve(ctx, name) {
            Ok(plugin) => plugin,
            Err(error) => {
                report.unsupported.push(format!("{label}: {error}"));
                continue;
            }
        };
        let scope = Scope {
            entry_id: Some(id),
            isolate,
            inject: inject_of(map),
            base_url: base_url.map(str::to_owned),
            ..Scope::default()
        };
        let config = map
            .get("config")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        match ctx.plugin(plugin, config, scope) {
            Ok(fiber) => report.entries[entry_index].fiber = Some(fiber),
            Err(error) => report.errors.push(format!("{label}: {error}")),
        }
    }
}

/// Whether two entries' own options differ at most in `config`.
fn same_except_config(old: &Value, new: &Value) -> bool {
    let strip = |options: &Value| {
        let mut options = options.as_object().cloned().unwrap_or_default();
        options.remove("config");
        options
    };
    strip(old) == strip(new)
}

fn children_of(map: &serde_json::Map<String, Value>) -> Vec<Value> {
    map.get("config")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// An isolated group: a fiber that owns its children's scope.
struct Group;

impl Plugin for Group {
    fn name(&self) -> &str {
        "@deepseek-ai/cordis-plugin-group"
    }
    fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
        Ok(())
    }
}

/// The profile tree as a live Loader (asks 51/53): it keeps its entries
/// and recomposes in place (app-boot `recomposeProfile`): an entry whose
/// own options and enablement are unchanged keeps its fiber; a changed one
/// restarts; a new one starts; a removed or newly disabled one stops.
/// Changed rows held back until their old fibers settle.
#[derive(Default)]
struct Deferral {
    stopped: Vec<Arc<Fiber>>,
    pending: Vec<Pending>,
}

struct Pending {
    ctx: Context,
    row: Value,
    tree: String,
    at: usize,
}

/// cordis `CordisError('INACTIVE_EFFECT')`.
const INACTIVE_EFFECT: &str = "cannot create effect on inactive context";

pub struct LiveLoader {
    ctx: Context,
    catalog: Arc<dyn Catalog>,
    base_url: Option<String>,
    entries: Mutex<Vec<MountedEntry>>,
}

/// The outcome of [`LiveLoader::recompose_settled`].
#[derive(Default, Debug)]
pub struct Recomposed {
    pub errors: Vec<String>,
    pub unsupported: Vec<String>,
    /// Required entries left inactive.
    pub warnings: Vec<String>,
}

impl LiveLoader {
    /// Mount `rows` below `ctx` and keep the entries.
    pub fn mount(
        ctx: &Context,
        rows: &[Value],
        catalog: Arc<dyn Catalog>,
        base_url: Option<&str>,
    ) -> (Arc<Self>, MountReport) {
        let mut report = MountReport::default();
        mount(ctx, rows, catalog.as_ref(), base_url, &mut report);
        let loader = Arc::new(Self {
            ctx: ctx.clone(),
            catalog,
            base_url: base_url.map(str::to_owned),
            entries: Mutex::new(report.entries.clone()),
        });
        (loader, report)
    }

    /// The current entries (`ctx.loader.entries()`), in tree order.
    pub fn entries(&self) -> Vec<MountedEntry> {
        self.entries.lock().unwrap().clone()
    }

    /// Apply a recomposed tree; `required` names entry ids (`include:<id>`)
    /// that must end active. Unchanged entries keep their fiber; changed
    /// ones restart with their subtree, new ones start, removed or newly
    /// disabled ones stop. In the original's order (spine7 review, ask B6):
    /// changed and new rows mount only after the old fibers of changed rows
    /// and the rows the new tree dropped finished their asynchronous
    /// disposers (cordis `Fiber.restart`, awaited by `Entry.update`;
    /// `recompose` stops dropped rows and awaits their disposal before the
    /// generation applies).
    pub fn recompose_settled(
        self: &Arc<Self>,
        rows: Vec<Value>,
        required: Vec<String>,
    ) -> BoxFuture<'static, Recomposed> {
        let this = self.clone();
        Box::pin(async move {
            crate::debug_assert_host_thread!();
            let mut deferral = Deferral::default();
            let (mut report, removed) = this.walk(&rows, &mut deferral);
            for fiber in deferral.stopped.iter().chain(&removed) {
                this.ctx.root().settle_scope(fiber.id).await;
            }
            // The root began unloading while the old fibers settled (a
            // reload racing a quit): nothing mounts under it (cordis
            // INACTIVE_EFFECT), so the unload does not meet new providers.
            if this.ctx.root().is_unloading() && !deferral.pending.is_empty() {
                report.errors.push(INACTIVE_EFFECT.to_owned());
                return this.finish(report, &required);
            }
            // Mount the changed and new rows in tree order, each where it
            // stands (positions shift by the entries mounted before it).
            let mut shift = 0;
            for pending in deferral.pending {
                let mut mounted = MountReport::default();
                mount_tree(
                    &pending.ctx,
                    std::slice::from_ref(&pending.row),
                    this.catalog.as_ref(),
                    this.base_url.as_deref(),
                    &mut mounted,
                    &pending.tree,
                );
                report.errors.extend(mounted.errors);
                report.unsupported.extend(mounted.unsupported);
                let at = (pending.at + shift).min(report.entries.len());
                shift += mounted.entries.len();
                report.entries.splice(at..at, mounted.entries);
            }
            this.finish(report, &required)
        })
    }

    /// Reconcile `rows` against the mounted entries and stop what the new
    /// tree no longer carries; the report and the fibers stopped for that.
    fn walk(
        &self,
        rows: &[Value],
        deferral: &mut Deferral,
    ) -> (MountReport, Vec<Arc<Fiber>>) {
        let old: Vec<MountedEntry> = self.entries();
        let mut report = MountReport::default();
        let mut kept: Vec<String> = Vec::new();
        self.reconcile(
            &self.ctx,
            rows,
            &old,
            &mut kept,
            &mut report,
            "include",
            deferral,
        );
        // Whatever the new tree no longer carries stops.
        let mut removed = Vec::new();
        for entry in &old {
            if kept.contains(&entry.id) {
                continue;
            }
            if let Some(fiber) = &entry.fiber {
                if fiber.state() != FiberState::Disposed {
                    fiber.stop(&self.ctx);
                    removed.push(fiber.clone());
                }
            }
        }
        (report, removed)
    }

    fn finish(&self, report: MountReport, required: &[String]) -> Recomposed {
        let mut warnings = Vec::new();
        for id in required {
            match report.entries.iter().find(|entry| &entry.id == id) {
                Some(entry) if entry.phase() == Some("active") => {}
                Some(entry) => {
                    warnings.push(match entry.fiber.as_ref().and_then(|fiber| fiber.error()) {
                        Some(error) => format!("{id} is not active: {error}"),
                        None => format!("{id} is not active"),
                    })
                }
                None => warnings.push(format!("{id} is not in the profile")),
            }
        }
        *self.entries.lock().unwrap() = report.entries;
        Recomposed {
            errors: report.errors,
            unsupported: report.unsupported,
            warnings,
        }
    }

    /// Stop an old entry and every entry of its subtree; the fibers
    /// stopped.
    fn stop_subtree(&self, old: &[MountedEntry], entry_id: &str) -> Vec<Arc<Fiber>> {
        let mut stopped = Vec::new();
        for entry in old {
            if entry.id == entry_id || entry.tree_entry_id.as_deref() == Some(entry_id) {
                if entry.id != entry_id {
                    stopped.extend(self.stop_subtree(old, &entry.id));
                }
                if let Some(fiber) = &entry.fiber {
                    if fiber.state() != FiberState::Disposed {
                        fiber.stop(&self.ctx);
                        stopped.push(fiber.clone());
                    }
                }
            }
        }
        stopped
    }

    fn reconcile(
        &self,
        ctx: &Context,
        rows: &[Value],
        old: &[MountedEntry],
        kept: &mut Vec<String>,
        report: &mut MountReport,
        tree: &str,
        deferral: &mut Deferral,
    ) {
        let base_url = self.base_url.as_deref();
        for row in &unique_rows(rows) {
            let Some(map) = row.as_object() else {
                report
                    .errors
                    .push(format!("entry must be an object: {row}"));
                continue;
            };
            let id = map.get("id").and_then(Value::as_str).unwrap_or_default();
            let entry_id = format!("include:{id}");
            let enabled = matches!(disabled(ctx, map, base_url), Ok(false));
            let previous = old.iter().find(|entry| entry.id == entry_id);
            let unchanged = previous.is_some_and(|entry| {
                entry.enabled == enabled
                    && entry.options == own_options(map)
                    && entry.tree_entry_id.as_deref() == Some(tree)
                    && entry
                        .fiber
                        .as_ref()
                        .map_or(true, |fiber| fiber.state() != FiberState::Disposed)
            });
            let group = crate::profile_tree::truthy(map.get("group"));
            if let (true, Some(entry)) = (unchanged, previous) {
                kept.push(entry_id.clone());
                report.entries.push(entry.clone());
                if group && enabled {
                    let child = match &entry.fiber {
                        Some(fiber) => ctx.for_fiber(fiber.clone()),
                        None => ctx.clone(),
                    };
                    self.reconcile(
                        &child,
                        &children_of(map),
                        old,
                        kept,
                        report,
                        &entry_id,
                        deferral,
                    );
                } else if group {
                    record_disabled(&children_of(map), base_url, report, &entry_id);
                }
                continue;
            }
            // Only the config changed and only in volatile values: the
            // running fiber takes it in place (ask 56, cordis Entry.update).
            if let Some(entry) = previous.filter(|entry| {
                !group
                    && enabled
                    && entry.enabled
                    && entry.tree_entry_id.as_deref() == Some(tree)
                    && same_except_config(&entry.options, &own_options(map))
            }) {
                let raw = map
                    .get("config")
                    .cloned()
                    .unwrap_or_else(|| Value::Object(Default::default()));
                if let Some(fiber) = &entry.fiber {
                    if fiber.update_config(ctx, raw) == ConfigUpdate::Kept {
                        kept.push(entry_id.clone());
                        report.entries.push(MountedEntry {
                            options: own_options(map),
                            ..entry.clone()
                        });
                        continue;
                    }
                }
            }
            // Changed or new: the previous fiber (and its subtree) stops
            // before the row mounts again.
            if previous.is_some() {
                let stopped = self.stop_subtree(old, &entry_id);
                // Cordis Fiber.restart: the reload waits for the old
                // fiber's disposal (fiber.ts:790-795).
                deferral.stopped.extend(stopped);
            }
            // A new row also waits: the rows the new tree drops stop, and
            // their disposal finishes, before the generation applies
            // (app-boot recompose), so a row that takes over a dropped
            // row's service finds it released.
            deferral.pending.push(Pending {
                ctx: ctx.clone(),
                row: row.clone(),
                tree: tree.to_owned(),
                at: report.entries.len(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_host::{Root, RootFacts};
    use serde_json::json;
    use std::collections::HashMap;

    struct Probe;
    impl Plugin for Probe {
        fn name(&self) -> &str {
            "probe"
        }
        fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
            Ok(())
        }
    }
    struct Probes;
    impl Catalog for Probes {
        fn resolve(&self, _ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
            match name {
                "probe" => Ok(Arc::new(Probe)),
                other => Err(format!("unknown {other}")),
            }
        }
    }

    fn root() -> Context {
        Root::new(RootFacts {
            home: std::env::temp_dir(),
            cwd: "/".into(),
            env: HashMap::new(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        })
    }

    type Log = Arc<Mutex<Vec<String>>>;
    struct Slow(Log, tokio::sync::watch::Receiver<bool>);
    impl Plugin for Slow {
        fn name(&self) -> &str {
            "slow"
        }
        fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
            let (log, mut gate) = (self.0.clone(), self.1.clone());
            log.lock().unwrap().push(format!("apply {config}"));
            ctx.effect_async(move || {
                Box::pin(async move {
                    let _ = gate.wait_for(|open| *open).await;
                    log.lock().unwrap().push(format!("disposed {config}"));
                })
            })
            .map(drop)
        }
    }
    struct SlowCatalog(Log, tokio::sync::watch::Receiver<bool>);
    impl Catalog for SlowCatalog {
        fn resolve(&self, _ctx: &Context, _name: &str) -> Result<Arc<dyn Plugin>, String> {
            Ok(Arc::new(Slow(self.0.clone(), self.1.clone())))
        }
    }

    /// spine7 review: a changed row's replacement mounts after the old
    /// fiber's asynchronous disposers settle (cordis Fiber.restart), and the
    /// recomposition resolves after removed rows finished disposing.
    #[tokio::test]
    async fn recompose_settled_waits_for_the_old_fibers() {
        let ctx = root();
        let log: Log = Arc::default();
        let (release, gate) = tokio::sync::watch::channel(false);
        let rows = vec![
            json!({"id": "s", "name": "slow", "config": 1}),
            json!({"id": "r", "name": "slow", "config": 9}),
        ];
        let (loader, _) =
            LiveLoader::mount(&ctx, &rows, Arc::new(SlowCatalog(log.clone(), gate)), None);
        let done = tokio::spawn(loader.recompose_settled(
            vec![json!({"id": "s", "name": "slow", "config": 2})],
            vec![],
        ));
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        assert_eq!(
            *log.lock().unwrap(),
            vec!["apply 1", "apply 9"],
            "mounted before the old fiber settled"
        );
        assert!(!done.is_finished());
        release.send_replace(true);
        let outcome = done.await.unwrap();
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        let log = log.lock().unwrap().clone();
        assert_eq!(log.len(), 5, "{log:?}");
        assert_eq!(log[4], "apply 2", "{log:?}");
        let entries = loader.entries();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].phase(), Some("active"));
    }

    struct ReleasesFirst(Arc<std::sync::atomic::AtomicUsize>);
    impl Plugin for ReleasesFirst {
        fn name(&self) -> &str {
            "releases-first"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            let released = self.0.clone();
            let listener = ctx.effect(move || {
                released.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            })?;
            ctx.effect_async(move || {
                // The synchronous part releases an older effect itself (the
                // SDK server's release_listeners).
                listener.dispose();
                Box::pin(async {})
            })?;
            Ok(())
        }
    }

    /// Ask 34 follow-up: an asynchronous disposer starts while the older
    /// effects are still registered, so its synchronous part can dispose
    /// them at unload, before it settles.
    #[tokio::test]
    async fn an_async_disposer_can_release_older_effects_at_unload() {
        let ctx = root();
        let released = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fiber = ctx
            .plugin(
                Arc::new(ReleasesFirst(released.clone())),
                Value::Null,
                Scope::default(),
            )
            .unwrap();
        fiber.stop(&ctx);
        assert_eq!(
            released.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "not released at unload"
        );
        ctx.root().settle().await;
        assert_eq!(released.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    struct SlowProvider(tokio::sync::watch::Receiver<bool>);
    impl Plugin for SlowProvider {
        fn name(&self) -> &str {
            "slow-provider"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            ctx.provide("svc", Arc::new(()), None)?;
            let mut gate = self.0.clone();
            ctx.effect_async(move || {
                Box::pin(async move {
                    let _ = gate.wait_for(|open| *open).await;
                })
            })?;
            Ok(())
        }
    }

    /// Cordis strict `get` (reflect.ts _getImpl): an unloading provider's
    /// service is not served, although its provision waits behind an
    /// asynchronous disposer (ask 34).
    #[tokio::test]
    async fn an_unloading_provider_is_not_served() {
        let ctx = root();
        let (release, gate) = tokio::sync::watch::channel(false);
        let provider = ctx
            .plugin(Arc::new(SlowProvider(gate)), Value::Null, Scope::default())
            .unwrap();
        assert!(ctx.get::<()>("svc").is_some());
        provider.stop(&ctx);
        assert!(ctx.get::<()>("svc").is_none(), "served while unloading");
        release.send_replace(true);
        ctx.root().settle().await;
        assert!(ctx.get::<()>("svc").is_none());
    }

    struct SlowProviders(tokio::sync::watch::Receiver<bool>);
    impl Catalog for SlowProviders {
        fn resolve(&self, _ctx: &Context, _name: &str) -> Result<Arc<dyn Plugin>, String> {
            Ok(Arc::new(SlowProvider(self.0.clone())))
        }
    }

    /// Ask B6: a row the new tree adds mounts only after the rows it drops
    /// finished disposing (app-boot recompose stops and awaits dropped rows
    /// before the generation applies), so a new row that provides a dropped
    /// row's service starts instead of failing with "already provided".
    #[tokio::test]
    async fn a_new_row_mounts_after_the_dropped_rows_settled() {
        let ctx = root();
        let (release, gate) = tokio::sync::watch::channel(false);
        let rows = vec![json!({"id": "old", "name": "slow-provider"})];
        let (loader, report) = LiveLoader::mount(&ctx, &rows, Arc::new(SlowProviders(gate)), None);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let done = tokio::spawn(loader.recompose_settled(
            vec![json!({"id": "new", "name": "slow-provider"})],
            vec!["include:new".into()],
        ));
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        assert!(!done.is_finished(), "mounted before the dropped row settled");
        release.send_replace(true);
        let outcome = done.await.unwrap();
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        let entries = loader.entries();
        assert_eq!(entries.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["include:new"]);
        assert!(ctx.get::<()>("svc").is_some());
    }

    /// Ask B6 (review): a reload already waiting for the old fibers when
    /// the root starts unloading mounts nothing (cordis INACTIVE_EFFECT).
    #[tokio::test]
    async fn a_recomposition_racing_the_root_unload_mounts_nothing() {
        let ctx = root();
        let log: Log = Arc::default();
        let (release, gate) = tokio::sync::watch::channel(false);
        let (loader, _) = LiveLoader::mount(
            &ctx,
            &[json!({"id": "s", "name": "slow", "config": 1})],
            Arc::new(SlowCatalog(log.clone(), gate)),
            None,
        );
        let reload = tokio::spawn(loader.recompose_settled(vec![json!({"id": "s", "name": "slow", "config": 2})], vec![]));
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        let unloading = ctx.clone();
        let unload = tokio::spawn(async move { unloading.dispose_all().await });
        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
        release.send_replace(true);
        let outcome = reload.await.unwrap();
        unload.await.unwrap();
        assert_eq!(outcome.errors, [INACTIVE_EFFECT]);
        assert!(!log.lock().unwrap().iter().any(|line| line == "apply 2"), "{:?}", log.lock().unwrap());
    }

    /// New rows keep the tree order of the recomposed rows.
    #[tokio::test]
    async fn new_rows_mount_in_tree_order() {
        let ctx = root();
        let log: Log = Arc::default();
        let (_release, gate) = tokio::sync::watch::channel(true);
        let row = |id: &str, config: u32| json!({"id": id, "name": "slow", "config": config});
        let (loader, _) = LiveLoader::mount(&ctx, &[row("a", 1)], Arc::new(SlowCatalog(log.clone(), gate)), None);
        let outcome = loader
            .recompose_settled(vec![row("b", 2), row("a", 1), row("c", 3), row("d", 4)], vec![])
            .await;
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(*log.lock().unwrap(), ["apply 1", "apply 2", "apply 3", "apply 4"]);
        let ids: Vec<String> = loader.entries().into_iter().map(|entry| entry.id).collect();
        assert_eq!(ids, ["include:b", "include:a", "include:c", "include:d"]);
    }

    /// The original's loader keeps one entry per id (group.ts `update` /
    /// `create`): a later row with an id already in its group replaces
    /// the earlier row at the earlier row's place, and its options win —
    /// at mount, in a recomposition, and for a later disabled row.
    #[tokio::test]
    async fn a_repeated_id_mounts_once_with_the_later_rows_options() {
        let ctx = root();
        let log: Log = Arc::default();
        let (_release, gate) = tokio::sync::watch::channel(true);
        let row = |id: &str, config: u32| json!({"id": id, "name": "slow", "config": config});
        let (loader, report) = LiveLoader::mount(
            &ctx,
            &[row("a", 1), row("b", 2), row("a", 3)],
            Arc::new(SlowCatalog(log.clone(), gate)),
            None,
        );
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(*log.lock().unwrap(), ["apply 3", "apply 2"]);
        let entries = loader.entries();
        let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, ["include:a", "include:b"]);
        assert_eq!(entries[0].options["config"], 3);
        // Recomposing the same rows keeps both fibers.
        let outcome = loader
            .recompose_settled(vec![row("a", 1), row("b", 2), row("a", 3)], vec![])
            .await;
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(*log.lock().unwrap(), ["apply 3", "apply 2"]);
        // A changed winning row replaces the running entry.
        let outcome = loader
            .recompose_settled(vec![row("a", 3), row("b", 2), row("a", 4)], vec![])
            .await;
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
        assert_eq!(*log.lock().unwrap(), ["apply 3", "apply 2", "disposed 3", "apply 4"]);
        assert_eq!(loader.entries()[0].options["config"], 4);
        // A later disabled row disables the entry; an earlier one does not.
        let disabled = json!({"id": "a", "name": "slow", "config": 4, "disabled": true});
        loader
            .recompose_settled(vec![disabled.clone(), row("b", 2), row("a", 4)], vec![])
            .await;
        assert_eq!(loader.entries()[0].phase(), Some("active"));
        loader
            .recompose_settled(vec![row("a", 4), row("b", 2), disabled], vec![])
            .await;
        let entries = loader.entries();
        assert_eq!(entries.len(), 2);
        assert!(!entries[0].enabled);
        // In a group's list the same rule holds.
        let mut grouped = MountReport::default();
        mount(
            &root(),
            &[json!({"id": "g", "group": true, "config": [row("x", 4), row("x", 5)]})],
            &SlowCatalog(log.clone(), _release.subscribe()),
            None,
            &mut grouped,
        );
        let ids: Vec<&str> = grouped.entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, ["include:g", "include:x"]);
        assert_eq!(log.lock().unwrap().last().map(String::as_str), Some("apply 5"));
    }

    struct Deferred(tokio::sync::watch::Receiver<Option<bool>>);
    impl Plugin for Deferred {
        fn name(&self) -> &str {
            "deferred"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            ctx.provide("svc", Arc::new(()), None)?;
            let mut gate = self.0.clone();
            ctx.defer_activation(Box::pin(async move {
                let _ = gate.wait_for(|outcome| outcome.is_some()).await;
                let ok = gate.borrow().unwrap();
                if ok {
                    Ok(())
                } else {
                    Err("connect failed".to_owned())
                }
            }))
        }
    }
    struct Dependent;
    impl Plugin for Dependent {
        fn name(&self) -> &str {
            "dependent"
        }
        fn inject(&self) -> crate::plugin_host::fiber::Inject {
            crate::plugin_host::fiber::Inject::required(&["svc"])
        }
        fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
            Ok(())
        }
    }

    /// Ask 23: a deferred activation keeps the fiber `Loading` and its
    /// service unserved (dependents pending) until the work resolves; a
    /// failure fails and unloads it.
    #[tokio::test]
    async fn deferred_activation_holds_the_fiber_loading() {
        for ok in [true, false] {
            let ctx = root();
            let (release, gate) = tokio::sync::watch::channel(None);
            let provider = ctx
                .plugin(Arc::new(Deferred(gate)), Value::Null, Scope::default())
                .unwrap();
            let dependent = ctx
                .plugin(Arc::new(Dependent), Value::Null, Scope::default())
                .unwrap();
            assert_eq!(provider.state(), FiberState::Loading);
            assert_eq!(dependent.state(), FiberState::Pending);
            assert!(ctx.get::<()>("svc").is_none(), "served while activating");
            release.send_replace(Some(ok));
            ctx.root().settle().await;
            if ok {
                assert_eq!(provider.state(), FiberState::Active);
                assert_eq!(dependent.state(), FiberState::Active);
                assert!(ctx.get::<()>("svc").is_some());
            } else {
                assert_eq!(provider.state(), FiberState::Failed);
                assert_eq!(provider.error().as_deref(), Some("connect failed"));
                assert_eq!(dependent.state(), FiberState::Pending);
            }
        }
        // Disposing a fiber mid-activation abandons the work: settle()
        // returns although the gate never opens.
        let ctx = root();
        let (_hold, gate) = tokio::sync::watch::channel(None);
        let provider = ctx
            .plugin(Arc::new(Deferred(gate)), Value::Null, Scope::default())
            .unwrap();
        provider.stop(&ctx);
        ctx.root().settle().await;
        assert_ne!(provider.state(), FiberState::Active);
    }

    /// Asks 51/53: entries record every row (disabled ones with their
    /// subtree, `include` vs group trees); recomposition keeps unchanged
    /// fibers, restarts changed ones, starts new ones, stops removed and
    /// newly disabled ones, and reports required entries left inactive.
    #[tokio::test]
    async fn live_loader_records_entries_and_recomposes_in_place() {
        let ctx = root();
        let rows = vec![
            json!({"id": "a", "name": "probe", "config": {"v": 1}}),
            json!({"id": "b", "name": "probe", "config": {"v": 1}}),
            json!({"id": "g", "group": true, "disabled": true, "config": [
                {"id": "c", "name": "probe"}
            ]}),
            json!({"id": "d", "name": "probe"}),
        ];
        let (loader, report) = LiveLoader::mount(&ctx, &rows, Arc::new(Probes), None);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let summary = |entries: &[MountedEntry]| -> Vec<(String, bool, Option<String>)> {
            entries
                .iter()
                .map(|e| (e.id.clone(), e.enabled, e.tree_entry_id.clone()))
                .collect()
        };
        let entries = loader.entries();
        assert_eq!(
            summary(&entries),
            vec![
                ("include:a".into(), true, Some("include".into())),
                ("include:b".into(), true, Some("include".into())),
                ("include:g".into(), false, Some("include".into())),
                ("include:c".into(), false, Some("include:g".into())),
                ("include:d".into(), true, Some("include".into())),
            ]
        );
        assert_eq!(entries[0].phase(), Some("active"));
        let fiber = |entries: &[MountedEntry], id: &str| {
            entries
                .iter()
                .find(|e| e.id == id)
                .and_then(|e| e.fiber.clone())
        };
        let (a0, b0, d0) = (
            fiber(&entries, "include:a").unwrap(),
            fiber(&entries, "include:b").unwrap(),
            fiber(&entries, "include:d").unwrap(),
        );
        let next = vec![
            json!({"id": "a", "name": "probe", "config": {"v": 1}}),
            json!({"id": "b", "name": "probe", "config": {"v": 2}}),
            json!({"id": "e", "name": "probe"}),
            json!({"id": "f", "name": "missing"}),
        ];
        let outcome = loader
            .recompose_settled(next, vec!["include:e".into(), "include:f".into()])
            .await;
        let entries = loader.entries();
        assert!(
            Arc::ptr_eq(&fiber(&entries, "include:a").unwrap(), &a0),
            "unchanged entry restarted"
        );
        assert!(
            !Arc::ptr_eq(&fiber(&entries, "include:b").unwrap(), &b0),
            "changed entry kept its fiber"
        );
        assert_eq!(b0.state(), FiberState::Disposed);
        assert_eq!(d0.state(), FiberState::Disposed, "removed entry still runs");
        assert_eq!(
            fiber(&entries, "include:e").unwrap().state(),
            FiberState::Active
        );
        assert_eq!(outcome.warnings, vec!["include:f is not active".to_owned()]);
    }

    /// A plugin with a volatile `servers` field: it logs every apply, every
    /// `loader/volatile-update` its own fiber hears, and rejects a candidate
    /// whose servers carry `bad` (its `internal/config` validator).
    struct Servers(Log);
    impl Plugin for Servers {
        fn name(&self) -> &str {
            "servers"
        }
        fn volatile_paths(&self) -> Vec<Vec<String>> {
            vec![vec!["servers".into()]]
        }
        fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
            let log = self.0.clone();
            let tag = config["tag"].as_str().unwrap_or_default().to_owned();
            log.lock().unwrap().push(format!("apply {tag}"));
            ctx.on::<super::super::events::LoaderVolatileUpdate>(Arc::new(
                move |paths: &[Vec<String>], config: &Value| {
                    log.lock().unwrap().push(format!("update {tag} {paths:?} {}", config["servers"]));
                },
            ))?;
            ctx.on::<super::super::events::InternalConfig>(Arc::new(|config: &Value| {
                match config["servers"].get("bad") {
                    Some(_) => Err("bad server".into()),
                    None => Ok(()),
                }
            }))?;
            Ok(())
        }
    }
    struct ServersCatalog(Log);
    impl Catalog for ServersCatalog {
        fn resolve(&self, _ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
            match name {
                "servers" => Ok(Arc::new(Servers(self.0.clone()))),
                "probe" => Ok(Arc::new(Probe)),
                other => Err(format!("unknown {other}")),
            }
        }
    }

    /// Ask 56 (cordis Entry.update + `_commitVolatile`): a config change
    /// confined to volatile values keeps the running fiber, commits the new
    /// config and tells only that fiber's listeners; an ordinary change, a
    /// non-config option change or a plugin without volatile fields
    /// restarts; a candidate its validator rejects keeps the old values.
    #[tokio::test]
    async fn volatile_config_changes_update_the_running_fiber() {
        let ctx = root();
        let log: Log = Arc::default();
        let row = |id: &str, tag: &str, servers: Value| {
            json!({"id": id, "name": "servers", "config": {"tag": tag, "servers": servers}})
        };
        let probe = |v: u64| json!({"id": "p", "name": "probe", "config": {"v": v}});
        let rows = vec![row("x", "x", json!({"a": 1})), row("y", "y", json!({"a": 1})), probe(1)];
        let (loader, _) = LiveLoader::mount(&ctx, &rows, Arc::new(ServersCatalog(log.clone())), None);
        let fiber = |id: &str| {
            loader
                .entries()
                .into_iter()
                .find(|e| e.id == id)
                .and_then(|e| e.fiber)
                .unwrap()
        };
        let (x0, y0, p0) = (fiber("include:x"), fiber("include:y"), fiber("include:p"));
        let take = || std::mem::take(&mut *log.lock().unwrap());
        assert_eq!(take(), vec!["apply x", "apply y"]);

        // Volatile only: kept, committed, heard by x's own listener alone.
        let rows = vec![row("x", "x", json!({"b": 2})), row("y", "y", json!({"a": 1})), probe(2)];
        let outcome = loader.recompose_settled(rows, vec![]).await;
        assert!(outcome.errors.is_empty() && outcome.warnings.is_empty());
        assert!(Arc::ptr_eq(&fiber("include:x"), &x0), "volatile change restarted");
        assert!(Arc::ptr_eq(&fiber("include:y"), &y0));
        assert!(!Arc::ptr_eq(&fiber("include:p"), &p0), "a plugin without volatile fields keeps its fiber");
        assert_eq!(take(), vec![r#"update x [["servers"]] {"b":2}"#]);
        assert_eq!(x0.config().unwrap()["servers"], json!({"b": 2}));
        assert_eq!(x0.raw_config()["servers"], json!({"b": 2}));
        let options = loader.entries().into_iter().find(|e| e.id == "include:x").unwrap().options;
        assert_eq!(options["config"]["servers"], json!({"b": 2}));

        // Rejected by the validator: kept, the running values unchanged.
        let rows = vec![row("x", "x", json!({"bad": 1})), row("y", "y", json!({"a": 1})), probe(2)];
        loader.recompose_settled(rows, vec![]).await;
        assert!(Arc::ptr_eq(&fiber("include:x"), &x0));
        assert!(take().is_empty());
        assert_eq!(x0.config().unwrap()["servers"], json!({"b": 2}));

        // An ordinary value changed with the volatile one: restart.
        let rows = vec![row("x", "x2", json!({"c": 3})), row("y", "y", json!({"a": 1})), probe(2)];
        loader.recompose_settled(rows, vec![]).await;
        assert!(!Arc::ptr_eq(&fiber("include:x"), &x0), "ordinary change kept the fiber");
        assert_eq!(x0.state(), FiberState::Disposed);
        assert_eq!(take(), vec!["apply x2"]);

        // A non-config option changed: restart.
        let x1 = fiber("include:x");
        let mut moved = row("x", "x2", json!({"d": 4}));
        moved["inject"] = json!([]);
        loader.recompose_settled(vec![moved, row("y", "y", json!({"a": 1})), probe(2)], vec![]).await;
        assert!(!Arc::ptr_eq(&fiber("include:x"), &x1), "an option change kept the fiber");
        assert_eq!(take(), vec!["apply x2"]);
    }

    #[test]
    fn equal_except_volatile_masks_fixed_paths_only() {
        use super::super::fiber::equal_except_volatile as eq;
        let paths = vec![vec!["a".to_owned(), "v".to_owned()]];
        assert!(eq(&json!({"a": {"v": 1, "o": 1}}), &json!({"a": {"v": 2, "o": 1}}), &paths));
        assert!(!eq(&json!({"a": {"v": 1, "o": 1}}), &json!({"a": {"v": 1, "o": 2}}), &paths));
        assert!(eq(&json!({}), &json!({"a": {"v": 3}}), &paths), "absent object is empty");
        assert!(!eq(&json!({"b": 1}), &json!({"b": 2}), &paths));
        assert!(!eq(&json!({"a": [1]}), &json!({"a": [2]}), &paths));
        assert!(eq(&json!(1), &json!(2), &[vec![]]), "an empty path is the whole config");
    }
}
