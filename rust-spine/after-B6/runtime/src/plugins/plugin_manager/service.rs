//! `PluginManager` of packages/boot/plugin-manager/src/index.ts: the
//! `pluginManager` service. Records (`BundleInfo`, `ChangeResult`, ...) are
//! JSON objects built in the original's key order.
use super::catalog::{self, OFFICIAL_ON_DEMAND_CATALOG};
use super::events::{self, Changed, InstallLog};
use super::failure::{management_error, Failure, UNAVAILABLE};
use super::hmr::{HmrService, HMR};
use super::install_spec::{dependency_spec, parse_install_spec, pinned_git_origin, ParsedInstallSpec, SpecError};
use super::operations::PackageManager;
use super::profile::{self, ProfileFacts};
use super::registry::{normalize_registry, PluginRegistries, Registry, NPMMIRROR_REGISTRY};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::Context;
use crate::plugins::plugin_inventory::{loader_entries, LoaderEntry};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// `Config` of the manager, with the original's defaults.
#[derive(Clone, Debug)]
pub struct Config {
    pub pnpm_command: String,
    pub output_bytes: usize,
    pub lock_wait_ms: u64,
    pub inspect_timeout_ms: u64,
    pub github_connection_timeout_ms: u64,
    pub git_transport_timeout_ms: u64,
    pub idle_timeout_ms: u64,
    pub registry: Option<String>,
    pub fallback_registries: Vec<String>,
    pub version_list_limit: usize,
    pub version_lookup_concurrency: usize,
    pub detail_max_bytes: u64,
    pub detail_image_max_bytes: u64,
    pub detail_fetch_timeout_ms: u64,
    pub detail_npm_file_sources: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pnpm_command: "pnpm".into(),
            output_bytes: 16384,
            lock_wait_ms: 120000,
            inspect_timeout_ms: 20000,
            github_connection_timeout_ms: 5000,
            git_transport_timeout_ms: 5000,
            idle_timeout_ms: 600000,
            registry: None,
            fallback_registries: vec![NPMMIRROR_REGISTRY.into()],
            version_list_limit: 20,
            version_lookup_concurrency: 4,
            detail_max_bytes: 1024 * 1024,
            detail_image_max_bytes: 5 * 1024 * 1024,
            detail_fetch_timeout_ms: 15000,
            detail_npm_file_sources: super::bundle_detail::NPM_FILE_SOURCES.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Config {
    /// Read the plugin row's configuration (`PluginManager.Config`).
    pub fn from_value(value: &Value) -> Result<Self, String> {
        let mut config = Self::default();
        let integer = |key: &str, min: u64| -> Result<Option<u64>, String> {
            match value.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => {
                    let n = v.as_f64().filter(|n| n.fract() == 0.0 && *n >= min as f64).ok_or_else(|| format!("{key} must be an integer of at least {min}"))?;
                    Ok(Some(n as u64))
                }
            }
        };
        if let Some(command) = value.get("pnpmCommand").and_then(Value::as_str) {
            config.pnpm_command = command.into();
        }
        if let Some(n) = integer("outputBytes", 1)? {
            config.output_bytes = n as usize;
        }
        if let Some(n) = integer("lockWaitMs", 0)? {
            config.lock_wait_ms = n;
        }
        if let Some(n) = integer("inspectTimeoutMs", 1000)? {
            config.inspect_timeout_ms = n;
        }
        if let Some(n) = integer("githubConnectionTimeoutMs", 1000)? {
            config.github_connection_timeout_ms = n;
        }
        if let Some(n) = integer("gitTransportTimeoutMs", 1000)? {
            config.git_transport_timeout_ms = n;
        }
        if let Some(n) = integer("idleTimeoutMs", 1000)? {
            config.idle_timeout_ms = n;
        }
        if let Some(n) = integer("versionListLimit", 1)? {
            config.version_list_limit = n as usize;
        }
        if let Some(n) = integer("versionLookupConcurrency", 1)? {
            config.version_lookup_concurrency = n as usize;
        }
        if let Some(n) = integer("detailMaxBytes", 1)? {
            config.detail_max_bytes = n;
        }
        if let Some(n) = integer("detailImageMaxBytes", 1)? {
            config.detail_image_max_bytes = n;
        }
        if let Some(n) = integer("detailFetchTimeoutMs", 1)? {
            config.detail_fetch_timeout_ms = n;
        }
        if let Some(list) = value.get("detailNpmFileSources").and_then(Value::as_array) {
            let sources: Vec<String> = list
                .iter()
                .map(|v| v.as_str().filter(|s| super::bundle_detail::NPM_FILE_SOURCES.contains(s)).map(str::to_owned).ok_or("detailNpmFileSources must name npm file CDNs"))
                .collect::<Result<_, _>>()?;
            if sources.is_empty() {
                return Err("detailNpmFileSources must not be empty".into());
            }
            config.detail_npm_file_sources = sources;
        }
        if let Some(registry) = value.get("registry").and_then(Value::as_str) {
            if !super::registry::REGISTRY_URL.is_match(registry) {
                return Err(format!("registry must be an http(s) URL: {registry}"));
            }
            config.registry = Some(registry.into());
        }
        if let Some(list) = value.get("fallbackRegistries").and_then(Value::as_array) {
            config.fallback_registries = list
                .iter()
                .map(|v| v.as_str().filter(|s| super::registry::REGISTRY_URL.is_match(s)).map(str::to_owned).ok_or("fallbackRegistries must hold http(s) URLs"))
                .collect::<Result<_, _>>()?;
        }
        Ok(config)
    }
}

/// One installation the manager owns until its call settles (`InstallControl`).
struct InstallControl {
    abort: watch::Sender<bool>,
    applying: bool,
    /// The settled call: its result, or the rejection of `change()`.
    result: watch::Receiver<Option<Result<Map<String, Value>, String>>>,
}

/// The `pluginManager` service.
pub struct PluginManager {
    pub(super) ctx: Context,
    pub(super) profile: ProfileFacts,
    pub(super) config: Config,
    pub(super) owner_entry_id: Option<String>,
    pub(super) configured: (Registry, Vec<String>),
    pub(super) package_manager: PackageManager,
    management_bundles: Mutex<HashSet<String>>,
    pub(super) installed_from: Mutex<HashMap<String, Registry>>,
    installs: Mutex<HashMap<String, InstallControl>>,
    pub(super) abort: watch::Sender<bool>,
    /// The npm file CDN client of offered bundles' detail documents.
    pub(super) fetcher: Mutex<Arc<dyn super::bundle_detail::Fetcher>>,
    /// Package operations in flight; disposal waits for them.
    pub(super) operations: tokio::sync::RwLock<()>,
}

/// `ChangeResult` under construction.
pub type ChangeResult = Map<String, Value>;

/// `messageOf(error)`.
pub fn message_of(error: &Failure) -> String {
    error.message()
}

impl PluginManager {
    pub fn new(ctx: &Context, profile: ProfileFacts, config: Config) -> Result<Arc<Self>, String> {
        let package_manager = PackageManager { command: config.pnpm_command.clone(), args: Vec::new(), env: Vec::new() };
        Self::with_package_manager(ctx, profile, config, package_manager)
    }

    /// `new` with the profile's own package manager (`profile.packageManager`).
    pub fn with_package_manager(ctx: &Context, profile: ProfileFacts, config: Config, package_manager: PackageManager) -> Result<Arc<Self>, String> {
        let configured = (
            config.registry.as_deref().map(normalize_registry).transpose()?,
            config.fallback_registries.iter().map(|r| normalize_registry(r)).collect::<Result<Vec<_>, _>>()?,
        );
        let manager = Arc::new(Self {
            ctx: ctx.clone(),
            owner_entry_id: ctx.fiber().entry_id.as_ref().map(|id| format!("include:{id}")),
            package_manager,
            profile,
            config,
            configured,
            management_bundles: Mutex::default(),
            installed_from: Mutex::default(),
            installs: Mutex::default(),
            abort: watch::channel(false).0,
            fetcher: Mutex::new(Arc::new(super::bundle_detail::HttpFetcher)),
            operations: tokio::sync::RwLock::new(()),
        });
        for name in manager.profile.started_bundles.clone() {
            manager.protects_manager(&name);
        }
        Ok(manager)
    }

    /// The managed profile's directory (`profileContext.dir`).
    pub fn profile_dir(&self) -> &std::path::Path {
        &self.profile.dir
    }

    /// The profile's working directory (`profileContext.cwd`).
    pub fn profile_cwd(&self) -> &str {
        &self.profile.cwd
    }

    pub(super) fn hmr(&self) -> Option<Arc<HmrService>> {
        self.ctx.get::<HmrService>(HMR)
    }

    pub(super) fn aborted(&self) -> bool {
        *self.abort.borrow()
    }

    /// The manager's disposal signal.
    pub(super) fn lifetime(&self) -> Signal {
        self.abort.subscribe()
    }

    /// Dispose: abort package operations and wait for them.
    pub async fn dispose(&self) {
        let _ = self.abort.send(true);
        let _ = self.operations.write().await;
    }

    fn entries(&self) -> Vec<LoaderEntry> {
        loader_entries(&self.ctx)
    }

    // ---- reads -------------------------------------------------------

    /// `listVersionExemptions()`.
    pub fn list_version_exemptions(&self) -> Value {
        let read = crate::profile_compatibility::read_profile(&self.profile.dir);
        json!({"exemptions": read.exemptions, "warnings": read.warnings})
    }

    /// `listPlugins()`.
    pub async fn list_plugins(&self) -> Result<Vec<Value>, Failure> {
        let patches = profile::read_profile_patches(&self.profile).map_err(Failure::profile_read)?;
        let rows = profile::flatten(&profile::compose_entries(&patches).map_err(Failure::profile_read)?);
        let snapshot = crate::plugins::plugin_inventory::read_plugin_inventory(&self.ctx).await.map_err(Failure::Other)?;
        let entries = self.entries();
        let mut out = Vec::new();
        for entry in snapshot["entries"].as_array().into_iter().flatten() {
            let mut info = entry.as_object().cloned().unwrap_or_default();
            let entry_id = entry["entryId"].as_str().unwrap_or_default();
            let module = entry["moduleName"].as_str().unwrap_or_default();
            let actual = entries.iter().find(|row| row.id == entry_id);
            let option_id = actual.and_then(|a| a.options.get("id")).and_then(Value::as_str);
            let candidates: Vec<&Value> = rows.iter().filter(|row| row.get("id").and_then(Value::as_str).is_some() && row.get("id").and_then(Value::as_str) == option_id).collect();
            if catalog::is_protected(module) || Some(entry_id) == self.owner_entry_id.as_deref() {
                info.insert("readOnlyReason".into(), json!("management-required"));
            } else if candidates.len() != 1
                || candidates[0].get("name").and_then(Value::as_str) != Some(module)
                || actual.and_then(|a| a.tree_entry_id.as_deref()) != Some("include")
            {
                info.insert("readOnlyReason".into(), json!("unaddressable"));
            } else {
                info.insert("patchId".into(), candidates[0]["id"].clone());
            }
            out.push(Value::Object(info));
        }
        Ok(out)
    }

    /// `listBundles()`.
    pub fn list_bundles(&self) -> Result<Vec<Value>, Failure> {
        self.listing(None)
    }

    /// `listing(only)`: the records with their update eligibility.
    pub(super) fn listing(&self, only: Option<&HashSet<String>>) -> Result<Vec<Value>, Failure> {
        Ok(self
            .read_bundles(only)?
            .into_iter()
            .map(|bundle| match update_refusal(Some(&bundle), bundle["name"].as_str().unwrap_or_default()) {
                Err(_) => bundle,
                Ok(target) => {
                    let mut bundle = bundle;
                    bundle.as_object_mut().expect("bundle").insert("update".into(), json!(target.kind()));
                    bundle
                }
            })
            .collect())
    }

    /// One listed bundle by name.
    pub(super) fn listed(&self, name: &str) -> Result<Option<Value>, Failure> {
        let only: HashSet<String> = [name.to_owned()].into();
        Ok(self.listing(Some(&only))?.into_iter().find(|bundle| bundle["name"] == name))
    }

    fn read_bundles(&self, only: Option<&HashSet<String>>) -> Result<Vec<Value>, Failure> {
        let manifest = profile::read_manifest(&self.profile.dir).map_err(Failure::profile_read)?;
        let installation = profile::installation_manifest().map_err(Failure::profile_read)?;
        let selected = profile::bundle_selection(&manifest);
        let recorded = profile::dependencies(&manifest);
        let shipped_set = profile::dependencies(&installation);
        let mut names: Vec<String> = Vec::new();
        let catalog_names: Vec<String> = OFFICIAL_ON_DEMAND_CATALOG.iter().map(|e| catalog::package_name(e).to_owned()).collect();
        for name in selected.iter().chain(recorded.keys()).chain(shipped_set.keys()).chain(catalog_names.iter()) {
            if !names.contains(name) && only.is_none_or(|only| only.contains(name)) {
                names.push(name.clone());
            }
        }
        let runtime_version = profile::runtime_version().map_err(Failure::profile_read)?;
        let mut bundles = Vec::new();
        for name in names {
            let installed = recorded.contains_key(&name);
            let optional = catalog::optional_bundles().contains(&name);
            let enabled = selected.contains(&name);
            let shipped = shipped_set.contains_key(&name);
            let offered = OFFICIAL_ON_DEMAND_CATALOG.iter().find(|entry| catalog::package_name(entry) == name);
            let official = optional || offered.is_some();
            let mut target: Option<Value> = None;
            let mut target_error: Option<Value> = None;
            if offered.is_some() {
                // A released installation offers the exact package at its own version.
                target = Some(json!({"spec": format!("{name}@{runtime_version}"), "version": runtime_version}));
            }
            let catalog_meta = offered.map(|entry| entry["meta"].clone());
            let mut out = Map::new();
            let put = |out: &mut Map<String, Value>, key: &str, value: Value| {
                out.insert(key.into(), value);
            };
            if let (Some(entry), false, false) = (offered, installed, shipped) {
                let platform_error = profile::assert_platform(entry.get("platforms")).err().map(|e| management_error(&e));
                let error = platform_error.clone().or(target_error.clone()).or_else(|| enabled.then(|| json!({"code": "not-bundle"})));
                put(&mut out, "name", json!(name));
                put(&mut out, "official", json!(official));
                put(&mut out, "availability", json!("missing"));
                if let Some(meta) = &catalog_meta {
                    put(&mut out, "meta", meta.clone());
                }
                if let Some(target) = &target {
                    put(&mut out, "installTarget", target.clone());
                }
                put(&mut out, "enabled", json!(enabled));
                put(&mut out, "installed", json!(installed));
                put(&mut out, "optional", json!(optional));
                if platform_error.as_ref().is_some_and(|e| e["code"] == "unsupported-platform") {
                    put(&mut out, "listedByDefault", json!(false));
                }
                put(&mut out, "removable", json!(enabled));
                put(&mut out, "rows", json!([]));
                put(&mut out, "overrides", json!([]));
                if let Some(error) = error {
                    put(&mut out, "error", error);
                }
                bundles.push(Value::Object(out));
                continue;
            }
            let owned = installed && !shipped;
            let removable = owned || (enabled && !installed && !shipped);
            let source_of = |package_name: Option<&str>| -> Option<String> {
                owned.then(|| dependency_spec(&name, recorded[&name].as_str().unwrap_or_default(), &self.profile.dir.to_string_lossy(), package_name))
            };
            let read_only = self.protects_manager(&name);
            let mut availability = "missing";
            let mut version: Option<String> = None;
            let mut listing: Option<bool> = None;
            let attempt = (|| -> Result<Option<Value>, Failure> {
                let info = profile::bundle_manifest(&name, &self.profile.dir)?;
                availability = if shipped { "installation" } else { "profile" };
                let Some(info) = info else {
                    if !(enabled || offered.is_some()) {
                        return Ok(None);
                    }
                    let mut out = Map::new();
                    out.insert("name".into(), json!(name));
                    out.insert("official".into(), json!(official));
                    out.insert("availability".into(), json!(availability));
                    if let Some(meta) = &catalog_meta {
                        out.insert("meta".into(), meta.clone());
                    }
                    if let Some(target) = &target {
                        out.insert("installTarget".into(), target.clone());
                    }
                    if let Some(source) = source_of(None) {
                        out.insert("source".into(), json!(source));
                    }
                    out.insert("enabled".into(), json!(enabled));
                    out.insert("installed".into(), json!(installed));
                    out.insert("optional".into(), json!(optional));
                    out.insert("removable".into(), json!(removable && !read_only));
                    if read_only {
                        out.insert("readOnlyReason".into(), json!("management-required"));
                    }
                    out.insert("error".into(), target_error.clone().unwrap_or_else(|| json!({"code": "not-bundle"})));
                    out.insert("rows".into(), json!([]));
                    out.insert("overrides".into(), json!([]));
                    return Ok(Some(Value::Object(out)));
                };
                version = info.get("version").and_then(Value::as_str).map(str::to_owned);
                let listed_by_default = info.pointer("/dsh/bundle/listedByDefault");
                let listing_diagnostic = match listed_by_default {
                    None | Some(Value::Bool(_)) => None,
                    Some(_) => Some("dsh.bundle.listedByDefault must be a boolean"),
                };
                if let Some(Value::Bool(b)) = listed_by_default {
                    listing = Some(*b);
                }
                if let Some(issue) = profile::incompatibility(&info, &self.profile.dir)? {
                    return Err(Failure::incompatible(vec![issue]));
                }
                let dir = profile::resolve_bundle_dir(&name, &self.profile.dir)?;
                let package_name = info.get("name").and_then(Value::as_str).unwrap_or(&name).to_owned();
                let read = match &catalog_meta {
                    Some(meta) => Some(meta.clone()),
                    None => plugin_meta(&package_name, &dir, &self.profile.dir),
                };
                let meta = match listing_diagnostic {
                    None => read,
                    Some(diagnostic) => {
                        let mut meta = read.and_then(|m| m.as_object().cloned()).unwrap_or_default();
                        let error = match meta.get("error").and_then(Value::as_str) {
                            Some(existing) => format!("{existing}; {diagnostic}"),
                            None => diagnostic.to_owned(),
                        };
                        meta.insert("error".into(), json!(error));
                        Some(Value::Object(meta))
                    }
                };
                let platform_error = profile::assert_platform(info.pointer("/dsh/bundle/platforms")).err().map(|e| management_error(&e));
                if platform_error.as_ref().is_some_and(|e| e["code"] == "unsupported-platform") {
                    listing = Some(false);
                }
                let error = platform_error.or(target_error.clone());
                let declared = self.declared_rows(&name, &info)?;
                let mut out = Map::new();
                out.insert("name".into(), json!(name));
                out.insert("official".into(), json!(official));
                out.insert("availability".into(), json!(availability));
                if let Some(listed) = listing {
                    out.insert("listedByDefault".into(), json!(listed));
                }
                if let Some(target) = &target {
                    out.insert("installTarget".into(), target.clone());
                }
                if let Some(version) = &version {
                    out.insert("version".into(), json!(version));
                }
                if let Some(description) = info.get("description").and_then(Value::as_str).filter(|d| !d.is_empty()) {
                    out.insert("description".into(), json!(description));
                }
                if let Some(meta) = meta {
                    out.insert("meta".into(), meta);
                }
                if let Some(source) = source_of(info.get("name").and_then(Value::as_str)) {
                    out.insert("source".into(), json!(source));
                }
                out.insert("enabled".into(), json!(enabled));
                out.insert("installed".into(), json!(installed));
                out.insert("optional".into(), json!(optional));
                out.insert("removable".into(), json!(removable && !read_only));
                if read_only {
                    out.insert("readOnlyReason".into(), json!("management-required"));
                }
                out.insert("rows".into(), declared.0);
                out.insert("overrides".into(), declared.1);
                if let Some(error) = error {
                    out.insert("error".into(), error);
                }
                Ok(Some(Value::Object(out)))
            })();
            match attempt {
                Ok(Some(bundle)) => bundles.push(bundle),
                Ok(None) => {}
                Err(error) => {
                    if enabled || installed || optional || offered.is_some() {
                        let mut out = Map::new();
                        out.insert("name".into(), json!(name));
                        out.insert("official".into(), json!(official));
                        out.insert("availability".into(), json!(availability));
                        if let Some(listed) = listing {
                            out.insert("listedByDefault".into(), json!(listed));
                        }
                        if let Some(meta) = &catalog_meta {
                            out.insert("meta".into(), meta.clone());
                        }
                        if let Some(target) = &target {
                            out.insert("installTarget".into(), target.clone());
                        }
                        if let Some(version) = &version {
                            out.insert("version".into(), json!(version));
                        }
                        if let Some(source) = source_of(None) {
                            out.insert("source".into(), json!(source));
                        }
                        out.insert("enabled".into(), json!(enabled));
                        out.insert("installed".into(), json!(installed));
                        out.insert("optional".into(), json!(optional));
                        out.insert("removable".into(), json!(removable && !read_only));
                        if read_only {
                            out.insert("readOnlyReason".into(), json!("management-required"));
                        }
                        out.insert("error".into(), target_error.take().unwrap_or_else(|| management_error(&error)));
                        out.insert("rows".into(), json!([]));
                        out.insert("overrides".into(), json!([]));
                        bundles.push(Value::Object(out));
                    }
                }
            }
        }
        Ok(bundles)
    }

    /// `declaredRows(name, info)`: `(rows, overrides)`.
    fn declared_rows(&self, name: &str, info: &Value) -> Result<(Value, Value), Failure> {
        if info.pointer("/dsh/bundle").is_none() {
            return Ok((json!([]), json!([])));
        }
        let dir = profile::resolve_bundle_dir(name, &self.profile.dir)?;
        let patches = profile::bundle_patches(name, &self.profile.dir)?;
        let mut live: HashMap<String, (String, Option<String>)> = HashMap::new();
        for entry in self.entries() {
            if let Some(id) = entry.options.get("id").and_then(Value::as_str) {
                live.insert(id.to_owned(), (entry.id.clone(), entry.base_url.clone()));
            }
        }
        let inserts: Vec<profile::Row> = patches.iter().filter(|p| p.contains_key("insert")).cloned().collect();
        let mut rows = Vec::new();
        let mut declared = HashSet::new();
        for row in profile::flatten(&profile::compose_entries(&inserts)?) {
            let (Some(id), Some(module)) = (row.get("id").and_then(Value::as_str), row.get("name").and_then(Value::as_str)) else { continue };
            if row.get("group") == Some(&Value::Bool(true)) {
                continue;
            }
            let mut out = Map::new();
            out.insert("rowId".into(), json!(id));
            out.insert("moduleName".into(), json!(module));
            if let Some((entry_id, _)) = live.get(id) {
                out.insert("entryId".into(), json!(entry_id));
            }
            // `packages?.metaOf(...)`: row metadata needs the `pluginPackages` resolution.
            if self.ctx.has("pluginPackages") {
                if let Some(meta) = plugin_meta(module, &dir, &self.profile.dir) {
                    out.insert("meta".into(), meta);
                }
            }
            declared.insert(id.to_owned());
            rows.push(Value::Object(out));
        }
        let mut overrides: Vec<String> = Vec::new();
        for patch in &patches {
            if patch.contains_key("insert") {
                continue;
            }
            if let Some(id) = patch.get("id").and_then(Value::as_str) {
                if !declared.contains(id) && !overrides.iter().any(|o| o == id) {
                    overrides.push(id.to_owned());
                }
            }
        }
        Ok((Value::Array(rows), json!(overrides)))
    }

    /// `bundleRows(name)`.
    pub(super) fn bundle_rows(&self, name: &str) -> Result<Vec<Value>, Failure> {
        profile::bundle_rows(name, &self.profile.dir).map_err(Failure::Other)
    }

    /// `protectsManager(name)`.
    pub(super) fn protects_manager(&self, name: &str) -> bool {
        if self.management_bundles.lock().unwrap().contains(name) {
            return true;
        }
        let Ok(rows) = self.bundle_rows(name) else { return false };
        let protected = rows.iter().any(|row| {
            row.get("name").and_then(Value::as_str).is_some_and(catalog::is_protected)
                || row.get("id").and_then(Value::as_str).map(|id| format!("include:{id}")) == self.owner_entry_id
        });
        if protected {
            self.management_bundles.lock().unwrap().insert(name.to_owned());
        }
        protected
    }

    /// `registries()`.
    pub async fn registries(&self) -> PluginRegistries {
        PluginRegistries {
            registry: self.configured.0.clone(),
            fallback_registries: self.configured.1.clone(),
            resolved: super::operations::read_profile_registry(&self.profile.dir, &self.package_manager, self.config.inspect_timeout_ms).await,
        }
    }

    // ---- bundle detail ---------------------------------------------------

    /// Replace the CDN client (tests record CDN answers instead of the network).
    pub fn set_fetcher(&self, fetcher: Arc<dyn super::bundle_detail::Fetcher>) {
        *self.fetcher.lock().unwrap() = fetcher;
    }

    fn detail_options(&self) -> super::bundle_detail::DetailOptions {
        super::bundle_detail::DetailOptions {
            profile_dir: self.profile.dir.clone(),
            max_document_bytes: self.config.detail_max_bytes,
            max_image_bytes: self.config.detail_image_max_bytes,
            npm_file_sources: self.config.detail_npm_file_sources.clone(),
            timeout: std::time::Duration::from_millis(self.config.detail_fetch_timeout_ms),
            fetcher: self.fetcher.lock().unwrap().clone(),
            lifetime: Some(self.lifetime()),
        }
    }

    fn listed_bundle(&self, name: &str) -> Result<Value, crate::plugin_host::remote_error::RemoteError> {
        use crate::plugin_host::remote_error::RemoteError;
        let bundles = self.list_bundles().map_err(|e| RemoteError::new("gateway/internal", e.message(), Value::Null))?;
        bundles
            .into_iter()
            .find(|b| b["name"] == name)
            .ok_or_else(|| RemoteError::new("plugin-manager/unknown-bundle", format!("No such bundle: {name}"), json!({"name": name})))
    }

    /// `readBundleDetail(name, language, { npmFileSources })`.
    pub async fn read_bundle_detail(&self, name: &str, language: &str, npm_file_sources: &[String]) -> Result<Value, crate::plugin_host::remote_error::RemoteError> {
        let bundle = self.listed_bundle(name)?;
        super::bundle_detail::read_bundle_document(&bundle, language, npm_file_sources, &self.detail_options()).await
    }

    /// `GET /api/plugin-manager/detail-file?bundle=&document=&path=[&sources=]`
    /// (`serveDetailFile`); `Err` is a failure the route rethrows.
    pub async fn serve_detail_file(&self, query: &str) -> Result<super::bundle_detail::DetailResponse, String> {
        use super::bundle_detail::detail_image_response;
        let params: Vec<(String, String)> = url::form_urlencoded::parse(query.trim_start_matches('?').as_bytes()).into_owned().collect();
        let get = |key: &str| params.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
        let cache = "no-store";
        let (Some(bundle), Some(document), Some(path)) = (get("bundle"), get("document"), get("path")) else {
            return Ok(detail_image_response(Err("invalid"), cache));
        };
        let sources: Vec<String> = get("sources").map(|s| s.split(',').map(str::to_owned).collect()).unwrap_or_default();
        let listed = match self.listed_bundle(&bundle) {
            Ok(listed) => listed,
            Err(error) if error.code == "plugin-manager/unknown-bundle" => return Ok(detail_image_response(Ok(None), cache)),
            Err(error) => return Err(error.message),
        };
        match super::bundle_detail::read_bundle_image(&listed, &document, &path, &sources, &self.detail_options()).await {
            Ok(image) => Ok(detail_image_response(Ok(image), cache)),
            Err(error) if error.code == "plugin-manager/unknown-bundle" => Ok(detail_image_response(Ok(None), cache)),
            Err(error) if error.code == "plugin-manager/detail-unavailable" => {
                let reason = error.details["reason"].as_str().unwrap_or("invalid").to_owned();
                Ok(detail_image_response(Err(reason.as_str()), cache))
            }
            Err(error) => Err(error.message),
        }
    }

    // ---- change machinery ---------------------------------------------

    /// `configure(operation)`: under `hmr.runExclusive` when HMR is present.
    pub(super) async fn configure<T: Send>(&self, operation: impl std::future::Future<Output = Result<T, Failure>> + Send) -> Result<T, Failure> {
        let apply = async {
            if self.aborted() {
                return Err(Failure::Other("This operation was aborted".into()));
            }
            operation.await
        };
        let Some(hmr) = self.hmr() else { return apply.await };
        let mut out = None;
        hmr.0.run_exclusive(Box::pin(async { out = Some(apply.await) })).await.map_err(Failure::Other)?;
        out.unwrap_or_else(|| Err(Failure::Other("HMR did not run the change".into())))
    }

    /// `reload(requiredIds)`.
    pub(super) async fn reload(&self, required_ids: Vec<String>) -> Result<Map<String, Value>, Failure> {
        let Some(hmr) = self.hmr() else {
            // Startup-only profiles recompose at restart; the saved patches still have to compose.
            let patches = profile::read_profile_patches(&self.profile)?;
            profile::compose_entries(&patches)?;
            return Ok(Map::from_iter([("warnings".to_owned(), json!([]))]));
        };
        let reconciled = hmr.0.reconcile_profile(required_ids).await.map_err(Failure::Other)?;
        let restart = reconciled.restart_reason.or_else(|| reconciled.pending.first().cloned());
        let mut out = Map::new();
        out.insert("warnings".into(), json!(reconciled.warnings));
        if let Some(restart) = restart {
            out.insert("restartReason".into(), json!(restart));
        }
        Ok(out)
    }

    /// `publishAndReload(requiredIds)`: without HMR there is no runtime
    /// resolution to publish in the port (no `pluginPackages`).
    pub(super) async fn publish_and_reload(&self, required_ids: Vec<String>) -> Result<Map<String, Value>, Failure> {
        self.reload(required_ids).await
    }

    /// `selectBundle(name, enabled)`.
    pub(super) fn select_bundle(&self, name: &str, enabled: bool) -> Result<(), Failure> {
        let mut manifest = profile::read_manifest(&self.profile.dir)?;
        let previous = profile::bundle_selection(&manifest);
        if enabled || !previous.iter().any(|n| n == name) {
            let metadata = profile::bundle_manifest(name, &self.profile.dir)?.ok_or(Failure::management("not-bundle"))?;
            if enabled {
                profile::assert_platform(metadata.pointer("/dsh/bundle/platforms"))?;
                if let Some(issue) = profile::incompatibility(&metadata, &self.profile.dir)? {
                    return Err(Failure::incompatible(vec![issue]));
                }
                self.bundle_rows(name)?;
            }
        }
        if !enabled && previous.iter().any(|n| n == name) && self.protects_manager(name) {
            return Err(Failure::management("management-required"));
        }
        let bundles: Vec<String> = if enabled {
            let mut list = previous.clone();
            if !list.iter().any(|n| n == name) {
                list.push(name.to_owned());
            }
            list
        } else {
            previous.iter().filter(|n| *n != name).cloned().collect()
        };
        if previous == bundles {
            return Ok(());
        }
        let object = manifest.as_object_mut().expect("manifest object");
        let mut dsh = object.get("dsh").and_then(Value::as_object).cloned().unwrap_or_default();
        let mut profile_field = dsh.get("profile").and_then(Value::as_object).cloned().unwrap_or_default();
        profile_field.insert("bundles".into(), json!(bundles));
        dsh.insert("profile".into(), Value::Object(profile_field));
        object.insert("dsh".into(), Value::Object(dsh));
        super::operations::save_manifest(&self.profile.dir, &manifest)?;
        if enabled {
            self.protects_manager(name);
        }
        Ok(())
    }

    fn disk_state(&self) -> Result<String, Failure> {
        let mut parts = Vec::new();
        for file in ["package.json", "cordis.patch.yml", "pnpm-workspace.yaml", crate::profile_contracts::EXEMPTIONS_FILE] {
            let path = self.profile.dir.join(file);
            match std::fs::read(&path) {
                Ok(bytes) => parts.push(String::from_utf8_lossy(&bytes).into_owned()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => parts.push(String::new()),
                Err(error) => return Err(Failure::Other(super::io_message(&error, "open", &path))),
            }
        }
        Ok(parts.join("\0"))
    }

    fn operation_target(&self, reason: &str, target: &str) -> Option<String> {
        if reason != "plugin" {
            let name = install_operation_target(target);
            return if reason == "install" || name.as_deref() == Some(target) { name } else { None };
        }
        (target.encode_utf16().count() <= 256 && self.entries().iter().any(|entry| entry.id == target)).then(|| target.to_owned())
    }

    fn operation_version(&self, reason: &str, target: Option<&str>) -> Option<String> {
        let target = target?;
        if reason == "install" {
            return None;
        }
        if reason != "plugin" {
            let manifest = profile::bundle_manifest(target, &self.profile.dir).ok()??;
            return diagnostic_version(manifest.get("version"));
        }
        let entry = self.entries().into_iter().find(|row| row.id == target)?;
        entry.base_url.as_ref()?;
        let name = entry.options.get("name").and_then(Value::as_str)?;
        let package = crate::profile_packages::bare_manifest(name, &self.profile.dir).ok()??;
        diagnostic_version(package.get("version"))
    }

    /// `change(operation, request, reason, identity)`.
    pub(super) async fn change<F, Fut>(
        &self,
        request: (&str, &str, Option<bool>),
        reason: &str,
        identity: Option<(Option<String>, Option<String>)>,
        operation: F,
    ) -> Result<ChangeResult, Failure>
    where
        F: FnOnce(Arc<Mutex<ChangeResult>>) -> Fut,
        Fut: std::future::Future<Output = Result<Option<&'static str>, Failure>>,
    {
        let (stage, target, enabled) = request;
        let id = crate::plugins::new_id();
        let (operation_target, version) = match identity {
            Some(identity) => identity,
            None => {
                let target = self.operation_target(reason, target);
                let version_target = if reason == "plugin" { Some(request.1.to_owned()) } else { target.clone() };
                (target, self.operation_version(reason, version_target.as_deref()))
            }
        };
        let mut facts = Map::new();
        facts.insert("id".into(), json!(id));
        facts.insert("reason".into(), json!(reason));
        facts.insert("stage".into(), json!(stage));
        facts.insert("target".into(), json!(operation_target));
        if let Some(version) = &version {
            facts.insert("version".into(), json!(version));
        }
        if let Some(enabled) = enabled {
            facts.insert("enabled".into(), json!(enabled));
        }
        let report = |phase: &str, extra: Map<String, Value>| {
            let mut record = facts.clone();
            record.insert("time".into(), json!(iso_now()));
            record.insert("phase".into(), json!(phase));
            for (key, value) in extra {
                record.insert(key, value);
            }
            events::report_operation(&self.ctx, Value::Object(record));
        };
        report("started", Map::new());
        let settled = async {
            let _lock = hold_profile_lock(&self.profile.dir.join("package.json"), self.config.lock_wait_ms).await?;
            if self.aborted() {
                return Err(Failure::Manager {
                    code: UNAVAILABLE,
                    message: "plugin-manager: the manager is disposed; retry after the Host reloads it".into(),
                });
            }
            let before = self.disk_state()?;
            let mut result = Map::new();
            result.insert("stage".into(), json!(stage));
            result.insert("target".into(), json!(target));
            if let Some(enabled) = enabled {
                result.insert("enabled".into(), json!(enabled));
            }
            result.insert("changed".into(), json!(false));
            if self.hmr().is_some() {
                result.insert("application".into(), json!("applied"));
            } else {
                result.insert("application".into(), json!("restart-required"));
                result.insert("restartReason".into(), json!("no-hmr"));
            }
            let shared = Arc::new(Mutex::new(result));
            let outcome = operation(shared.clone()).await;
            let mut result = Arc::try_unwrap(shared).map(|m| m.into_inner().unwrap()).unwrap_or_else(|shared| shared.lock().unwrap().clone());
            match outcome {
                Ok(Some(application)) => {
                    result.insert("application".into(), json!(application));
                }
                Ok(None) => {
                    if result["application"] == "applied" && result.contains_key("restartReason") {
                        result.insert("application".into(), json!("restart-required"));
                    }
                }
                Err(Failure::Cancelled) => {
                    result.insert("application".into(), json!("cancelled"));
                }
                Err(error) => {
                    result.insert("application".into(), json!("failed"));
                    result.insert("error".into(), management_error(&error));
                }
            }
            if result["application"] != "restart-required" {
                result.shift_remove("restartReason");
            }
            let changed = before != self.disk_state()?;
            result.insert("changed".into(), json!(changed));
            events::emit::<Changed>(&self.ctx, &json!({"reason": reason}));
            Ok(result)
        }
        .await;
        let settled = match settled {
            Ok(settled) => settled,
            Err(error) => {
                report("unknown", Map::new());
                return Err(error);
            }
        };
        let refused_version = if reason == "install" {
            settled
                .get("error")
                .and_then(|e| e.get("incompatible"))
                .and_then(Value::as_array)
                .and_then(|list| list.iter().find(|p| p["name"].as_str() == operation_target.as_deref()))
                .and_then(|p| p.get("version").cloned())
        } else {
            None
        };
        let observed = diagnostic_version(settled.get("version").or(refused_version.as_ref()));
        let mut extra = Map::new();
        extra.insert("stage".into(), settled["stage"].clone());
        extra.insert(
            "target".into(),
            match settled.get("bundle").and_then(Value::as_str) {
                Some(bundle) => json!(install_operation_target(bundle)),
                None => json!(operation_target),
            },
        );
        extra.insert("application".into(), settled["application"].clone());
        extra.insert("changed".into(), settled["changed"].clone());
        if let Some(version) = observed {
            extra.insert("version".into(), json!(version));
        }
        if let Some(code) = settled.get("error").and_then(|e| e.get("code")) {
            extra.insert("errorCode".into(), code.clone());
        }
        if let Some(reason) = settled.get("restartReason") {
            extra.insert("restartReason".into(), reason.clone());
        }
        report("settled", extra);
        Ok(settled)
    }

    // ---- simple changes -----------------------------------------------

    /// `setVersionExemption(packageVersion, runtimeVersion, enabled, acceptRisk)`.
    pub async fn set_version_exemption(&self, package_version: &str, runtime_version: &str, enabled: bool, accept_risk: bool) -> Result<ChangeResult, Failure> {
        let identity = exemption_operation_identity(package_version, runtime_version);
        self.change(("enable", package_version, Some(enabled)), "bundle", Some(identity), |result| async move {
            self.configure(async {
                crate::profile_compatibility::set_version_exemption(&self.profile.dir, package_version, runtime_version, enabled, accept_risk)
                    .map_err(|e| Failure::Other(e.to_string()))?;
                let reload = self.reload(Vec::new()).await?;
                result.lock().unwrap().extend(reload);
                Ok(None)
            })
            .await
        })
        .await
    }

    /// `setPluginEnabled(id, enabled)`.
    pub async fn set_plugin_enabled(&self, id: &str, enabled: bool) -> Result<ChangeResult, Failure> {
        self.change(("enable", id, Some(enabled)), "plugin", None, |result| async move {
            self.configure(async {
                let row = self.list_plugins().await?.into_iter().find(|item| item["entryId"] == id).ok_or(Failure::management("unknown-plugin"))?;
                if let Some(reason) = row.get("readOnlyReason").and_then(Value::as_str) {
                    return Err(Failure::management(if reason == "management-required" { "management-required" } else { "unaddressable" }));
                }
                let patch_id = row["patchId"].as_str().unwrap_or_default().to_owned();
                super::patch::write_plugin_enabled(&self.profile, &patch_id, row["moduleName"].as_str().unwrap_or_default(), enabled)?;
                let reload = self.reload(if enabled { vec![patch_id] } else { Vec::new() }).await?;
                result.lock().unwrap().extend(reload);
                let current = self.list_plugins().await?.into_iter().find(|item| item["entryId"] == id);
                Ok((current.and_then(|c| c.get("enabled").and_then(Value::as_bool)) != Some(enabled) && self.hmr().is_some()).then_some("overridden"))
            })
            .await
        })
        .await
    }

    /// `setBundleEnabled(name, enabled)`.
    pub async fn set_bundle_enabled(&self, name: &str, enabled: bool) -> Result<ChangeResult, Failure> {
        self.change(("enable", name, Some(enabled)), "bundle", None, |result| async move {
            self.configure(async {
                self.select_bundle(name, enabled)?;
                let reload = if enabled {
                    let ids = self.bundle_rows(name)?.iter().filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned)).collect();
                    self.publish_and_reload(ids).await?
                } else {
                    self.reload(Vec::new()).await?
                };
                result.lock().unwrap().extend(reload);
                Ok(None)
            })
            .await
        })
        .await
    }

    // ---- installs ------------------------------------------------------

    /// Register an installation under its request id (`installs.set`).
    pub(super) fn track_install(&self, request_id: &str) -> (watch::Receiver<bool>, watch::Sender<Option<Result<Map<String, Value>, String>>>) {
        let (abort, abort_rx) = watch::channel(false);
        let (result_tx, result_rx) = watch::channel(None);
        self.installs.lock().unwrap().insert(request_id.to_owned(), InstallControl { abort, applying: false, result: result_rx });
        (abort_rx, result_tx)
    }

    pub(super) fn set_applying(&self, request_id: &str) {
        if let Some(control) = self.installs.lock().unwrap().get_mut(request_id) {
            control.applying = true;
        }
    }

    pub(super) fn untrack_install(&self, request_id: &str) {
        self.installs.lock().unwrap().remove(request_id);
    }

    /// `waitForInstall(requestId)`: the active installation's result, or
    /// `Ok(None)` for no active request; a rejected installation rejects.
    pub async fn wait_for_install(&self, request_id: &str) -> Result<Option<Map<String, Value>>, String> {
        let Some(mut result) = self.installs.lock().unwrap().get(request_id).map(|c| c.result.clone()) else { return Ok(None) };
        let settled = result.wait_for(Option::is_some).await.map_err(|e| e.to_string())?.clone();
        settled.expect("settled").map(Some)
    }

    /// `cancelInstall(requestId)`.
    pub async fn cancel_install(&self, request_id: &str) -> Value {
        let (abort, mut result) = {
            let installs = self.installs.lock().unwrap();
            let Some(control) = installs.get(request_id) else { return json!({"status": "not-running"}) };
            if control.applying {
                return json!({"status": "too-late"});
            }
            (control.abort.clone(), control.result.clone())
        };
        events::emit::<super::events::InstallState>(&self.ctx, &json!({"requestId": request_id, "phase": "cancelling"}));
        let _ = abort.send(true);
        let _ = result.wait_for(Option::is_some).await;
        json!({"status": "cancelled"})
    }

    /// Emit one install-log chunk.
    pub(super) fn install_log(&self, chunk: Value) {
        events::emit::<InstallLog>(&self.ctx, &chunk);
    }
}

/// Display metadata of a module from a bundle directory (`readPluginMeta` / `metaOf`).
fn plugin_meta(name: &str, dir: &profile::BundleDir, profile_dir: &Path) -> Option<Value> {
    match dir {
        profile::BundleDir::Embedded(_) => crate::package_resources::plugin_meta(name),
        profile::BundleDir::Local(_) => crate::package_resources::profile_plugin_meta(name, profile_dir),
    }
}

/// `installOperationTarget(spec)`.
pub fn install_operation_target(spec: &str) -> Option<String> {
    match parse_install_spec(spec) {
        Ok(ParsedInstallSpec::Registry { name, .. }) => Some(name),
        _ => None,
    }
}

/// `diagnosticVersion(value)`.
pub fn diagnostic_version(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).filter(|v| v.encode_utf16().count() <= 128).map(str::to_owned)
}

/// `exemptionOperationIdentity(packageVersion, runtimeVersion)`.
fn exemption_operation_identity(package_version: &str, runtime_version: &str) -> (Option<String>, Option<String>) {
    if crate::profile_compatibility::validate_exemption(package_version, runtime_version).is_err() {
        return (None, None);
    }
    let separator = package_version.rfind('@').unwrap_or(0);
    (
        install_operation_target(&package_version[..separator]),
        diagnostic_version(Some(&json!(&package_version[separator + 1..]))),
    )
}

/// `new Date().toISOString()`.
pub fn iso_now() -> String {
    let now = chrono::Utc::now();
    now.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// What an update replaces (`UpdateTarget`).
pub enum UpdateTarget {
    Registry { installed: String, spec: ParsedInstallSpec, enabled: bool },
    Git { installed: String, source: String, origin: String, enabled: bool },
}

impl UpdateTarget {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Registry { .. } => "registry",
            Self::Git { .. } => "git",
        }
    }
    pub fn installed(&self) -> &str {
        match self {
            Self::Registry { installed, .. } | Self::Git { installed, .. } => installed,
        }
    }
    pub fn enabled(&self) -> bool {
        match self {
            Self::Registry { enabled, .. } | Self::Git { enabled, .. } => *enabled,
        }
    }
}

/// `parsedForRegistry(spec)`.
pub fn parsed_for_registry(spec: &str) -> Result<ParsedInstallSpec, Failure> {
    match parse_install_spec(spec) {
        Ok(parsed) => Ok(parsed),
        Err(SpecError::Invalid { .. }) => Ok(ParsedInstallSpec::Registry { spec: spec.into(), name: spec.into(), range: None }),
        Err(SpecError::Url(message)) => Err(Failure::Other(message)),
    }
}

/// `updateRefusal(bundle, name)`.
pub fn update_refusal(bundle: Option<&Value>, name: &str) -> Result<UpdateTarget, String> {
    let not_third_party = || format!("{name} is not a third-party package installed in this profile");
    let Some(bundle) = bundle else { return Err(not_third_party()) };
    let source = bundle.get("source").and_then(Value::as_str);
    if bundle["installed"] != true || bundle["availability"] != "profile" || bundle["official"] == true || source.is_none() {
        return Err(not_third_party());
    }
    let source = source.unwrap_or_default();
    let bundle_name = bundle["name"].as_str().unwrap_or_default();
    if bundle.get("readOnlyReason").is_some() {
        return Err(format!("{bundle_name} carries plugin management and cannot be removed"));
    }
    let installed = match bundle.get("version").and_then(Value::as_str) {
        Some(v) if super::versions::valid(v).is_some() => v.to_owned(),
        _ => return Err(format!("{bundle_name} declares no semver version")),
    };
    let enabled = bundle["enabled"] == true;
    if let Some(origin) = pinned_git_origin(source) {
        return Ok(UpdateTarget::Git { installed, source: source.to_owned(), origin, enabled });
    }
    let parsed = parsed_for_registry(source).map_err(|e| e.message())?;
    match &parsed {
        ParsedInstallSpec::Registry { name: parsed_name, range, .. }
            if parsed_name == bundle_name && !range.as_deref().is_some_and(|r| r.contains(':')) =>
        {
            Ok(UpdateTarget::Registry { installed, spec: parsed, enabled })
        }
        _ => Err(format!("{bundle_name} is installed neither from a registry under its own name nor from a Git commit")),
    }
}

/// A held profile lock (`withFileLock(join(dir, 'package.json'), ...)`):
/// the shared sync lock is taken on the blocking pool and released when
/// this guard drops.
pub struct ProfileLock {
    release: Option<std::sync::mpsc::Sender<()>>,
}

impl Drop for ProfileLock {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            let _ = release.send(());
        }
    }
}

/// Take the profile lock, waiting at most `wait_ms`.
pub async fn hold_profile_lock(path: &Path, wait_ms: u64) -> Result<ProfileLock, Failure> {
    let path = path.to_path_buf();
    let (acquired_tx, acquired_rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    tokio::spawn(crate::offthread::blocking(move || {
        let acquired = std::cell::Cell::new(Some(acquired_tx));
        let held = crate::atomic_write::with_file_lock(
            &path,
            crate::atomic_write::LockOptions { wait: Some(std::time::Duration::from_millis(wait_ms)), signal: None },
            || -> Result<(), crate::atomic_write::LockError> {
                if let Some(tx) = acquired.take() {
                    let _ = tx.send(Ok(()));
                }
                let _ = release_rx.recv();
                Ok(())
            },
        );
        if let (Err(error), Some(tx)) = (held, acquired.take()) {
            let _ = tx.send(Err(error.to_string()));
        }
    }));
    match acquired_rx.await {
        Ok(Ok(())) => Ok(ProfileLock { release: Some(release_tx) }),
        Ok(Err(message)) => Err(Failure::Other(message)),
        Err(_) => Err(Failure::Other("the profile lock could not be taken".into())),
    }
}
