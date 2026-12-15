//! The durable KV storage stack on plugin_host: `@deepseek-ai/dsh-storage`
//! (the `storage` hub and its backend registry), `@deepseek-ai/dsh-storage-json`
//! (the `json` backend) and `@deepseek-ai/dsh-storage-domain` (the
//! `storageDomain` facility that opens declared domains over routed backends).
//!
//! The port's domains keep their own units and schemas
//! ([`crate::projection_cache::DomainStorage`]): the facility does what the
//! original's `DomainFacility.open` decides before any unit opens (the
//! route, the backend, the `kv` facet, one open handle per domain name) and
//! hands the consumer the medium its unit opens over. Record loading and
//! schema validation stay with the consumer's unit (the schedule's
//! `ScheduleActivity::from_storage`).
//!
//! Known differences: no `sqlite` backend package (the desktop opens its
//! SQLite domains natively); a route naming it leaves the facility pending,
//! as an unregistered backend service does in the original. No backend-level
//! unit table (one open per unit name is enforced per domain name here), and
//! no `storage.form()` consumers beyond `domain`.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::Context;
use crate::projection_cache::DomainStorage;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};

pub const STORAGE_PACKAGE: &str = "@deepseek-ai/dsh-storage";
pub const JSON_PACKAGE: &str = "@deepseek-ai/dsh-storage-json";
pub const DOMAIN_PACKAGE: &str = "@deepseek-ai/dsh-storage-domain";
/// The hub's service name.
pub const STORAGE_SERVICE: &str = "storage";
/// The domain facility's service name (`ctx.storageDomain`).
pub const DOMAIN_SERVICE: &str = "storageDomain";

/// `storageBackendServiceKey(name)`.
pub fn backend_service_key(name: &str) -> String {
    format!("storage.backend.{name}")
}

/// `StorageError` / `DomainError`: a coded failure with the original's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError {
    pub code: &'static str,
    pub message: String,
}

impl StorageError {
    fn new(code: &'static str, message: String) -> Self {
        Self { code, message }
    }
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// One registered backend (`StorageBackend`): the medium its `kv` units
/// open over.
#[derive(Debug, PartialEq)]
pub enum StorageBackend {
    /// `JsonStorageBackend`: one `<unit>.json` (or `<unit>/` tree) per unit under `root`.
    Json { root: PathBuf },
}

impl StorageBackend {
    /// The `kv` facet's medium for one unit (`backend.kv.open`'s side that
    /// precedes the unit: the JSON root is created with mode 0700).
    fn kv_open(&self) -> Result<DomainStorage, StorageError> {
        match self {
            Self::Json { root } => {
                create_private_dir(root)
                    .map_err(|error| StorageError::new("io", format!("json backend root {}: {error}", root.display())))?;
                Ok(DomainStorage::Json(root.clone()))
            }
        }
    }
}

fn create_private_dir(root: &std::path::Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(root)
}

/// The `storage` hub: the backend registry and the mounted forms.
#[derive(Default)]
pub struct Storage {
    backends: Mutex<Vec<(String, Arc<StorageBackend>)>>,
    forms: Mutex<HashSet<String>>,
}

impl Storage {
    /// `backend.register(name, backend)`; the returned disposer removes only
    /// this registration.
    pub fn register(self: &Arc<Self>, name: &str, backend: Arc<StorageBackend>) -> Result<impl FnOnce() + Send + 'static, StorageError> {
        let mut backends = self.backends.lock().unwrap();
        if backends.iter().any(|(registered, _)| registered == name) {
            return Err(StorageError::new("duplicate-backend", format!("storage backend '{name}' is already registered")));
        }
        backends.push((name.to_owned(), backend.clone()));
        let (hub, name) = (Arc::downgrade(self), name.to_owned());
        Ok(move || {
            if let Some(hub) = hub.upgrade() {
                hub.backends.lock().unwrap().retain(|(registered, entry)| !(registered == &name && Arc::ptr_eq(entry, &backend)));
            }
        })
    }

    /// `backend.get(name)`.
    pub fn backend(&self, name: &str) -> Result<Arc<StorageBackend>, StorageError> {
        let backends = self.backends.lock().unwrap();
        if let Some((_, backend)) = backends.iter().find(|(registered, _)| registered == name) {
            return Ok(backend.clone());
        }
        let names: Vec<&str> = backends.iter().map(|(registered, _)| registered.as_str()).collect();
        let registered = if names.is_empty() { "none".to_owned() } else { names.join(", ") };
        Err(StorageError::new(
            "backend-not-found",
            format!("storage backend '{name}' is not registered (registered: {registered})"),
        ))
    }

    /// `backend.names()`.
    pub fn backend_names(&self) -> Vec<String> {
        self.backends.lock().unwrap().iter().map(|(name, _)| name.clone()).collect()
    }

    /// `mount(form, facility)`: one facility per form.
    fn mount(self: &Arc<Self>, form: &str) -> Result<impl FnOnce() + Send + 'static, StorageError> {
        if !self.forms.lock().unwrap().insert(form.to_owned()) {
            return Err(StorageError::new("duplicate-mount", format!("storage form '{form}' is already mounted")));
        }
        let (hub, form) = (Arc::downgrade(self), form.to_owned());
        Ok(move || {
            if let Some(hub) = hub.upgrade() {
                hub.forms.lock().unwrap().remove(&form);
            }
        })
    }

    /// Whether `form` is mounted (`form(name)` without `form-not-mounted`).
    pub fn has_form(&self, form: &str) -> bool {
        self.forms.lock().unwrap().contains(form)
    }
}

/// The validated `@deepseek-ai/dsh-storage-domain` config.
#[derive(Clone, Debug, PartialEq)]
pub struct DomainConfig {
    /// Default backend of every domain without a route.
    pub backend: String,
    /// Per-domain backend overrides.
    pub routes: BTreeMap<String, String>,
}

impl DomainConfig {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let resolved = crate::plugin_config::resolve("packages/storage/storage-domain/src/index.ts", "Config", Some(config))?
            .ok_or("Missing storage domain configuration")?;
        let backend = resolved["backend"].as_str().ok_or("storage-domain: backend must be a string")?.to_owned();
        let routes = resolved["routes"]
            .as_object()
            .map(|routes| {
                routes.iter().filter_map(|(domain, backend)| backend.as_str().map(|backend| (domain.clone(), backend.to_owned()))).collect()
            })
            .unwrap_or_default();
        Ok(Self { backend, routes })
    }

    /// Every backend the routes name, the default first, without repeats.
    fn backends(&self) -> Vec<String> {
        let mut names = vec![self.backend.clone()];
        for backend in self.routes.values() {
            if !names.contains(backend) {
                names.push(backend.clone());
            }
        }
        names
    }
}

/// `DomainFacility` (`ctx.storageDomain`): opens declared domains over routed
/// backends, one open handle per domain name.
pub struct DomainFacility {
    storage: Arc<Storage>,
    config: DomainConfig,
    reserved: Arc<Mutex<HashSet<String>>>,
}

impl DomainFacility {
    pub fn new(storage: Arc<Storage>, config: DomainConfig) -> Self {
        Self { storage, config, reserved: Arc::default() }
    }

    /// `open(spec)` up to the unit: refuse a name already open
    /// (`already-open`), resolve the route (`backend-not-found` from the
    /// hub), require the `kv` facet and open the unit's medium. A failure
    /// releases the name; the handle keeps it until it is closed or dropped.
    pub fn open(&self, name: &str) -> Result<OpenDomain, StorageError> {
        if !self.reserved.lock().unwrap().insert(name.to_owned()) {
            return Err(StorageError::new("already-open", format!("domain '{name}' is already open")));
        }
        let opened = (|| {
            let backend = self.route(name);
            self.storage.backend(backend)?.kv_open()
        })();
        match opened {
            Ok(storage) => Ok(OpenDomain { name: name.to_owned(), storage, reserved: Arc::downgrade(&self.reserved) }),
            Err(error) => {
                self.reserved.lock().unwrap().remove(name);
                Err(error)
            }
        }
    }

    /// The backend `name` routes to (`routes[name] ?? backend`).
    pub fn route(&self, name: &str) -> &str {
        self.config.routes.get(name).unwrap_or(&self.config.backend)
    }

    /// Whether `name` is open (`get(name) !== undefined`).
    pub fn is_open(&self, name: &str) -> bool {
        self.reserved.lock().unwrap().contains(name)
    }
}

/// An open domain's handle: the medium its unit opens over. Closing (or
/// dropping) it frees the name for a later open.
pub struct OpenDomain {
    name: String,
    storage: DomainStorage,
    reserved: Weak<Mutex<HashSet<String>>>,
}

impl OpenDomain {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn storage(&self) -> &DomainStorage {
        &self.storage
    }

    /// `Domain.close()`: release the name (after the consumer closed its unit).
    pub fn close(self) {}
}

impl Drop for OpenDomain {
    fn drop(&mut self) {
        if let Some(reserved) = self.reserved.upgrade() {
            reserved.lock().unwrap().remove(&self.name);
        }
    }
}

/// `@deepseek-ai/dsh-storage`: provides the `storage` hub.
struct StoragePlugin;

impl Plugin for StoragePlugin {
    fn name(&self) -> &str {
        STORAGE_PACKAGE
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.provide(STORAGE_SERVICE, Arc::new(Storage::default()), None)?;
        Ok(())
    }
}

/// `@deepseek-ai/dsh-storage-json` (`inject = ['storage']`): registers the
/// `json` backend and provides it as `storage.backend.json`.
struct JsonPlugin;

impl Plugin for JsonPlugin {
    fn name(&self) -> &str {
        JSON_PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&[STORAGE_SERVICE])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = crate::plugin_config::resolve("packages/storage/storage-json/src/index.ts", "Config", Some(&config))?
            .ok_or("Missing JSON storage configuration")?;
        let root = config["root"].as_str().ok_or("storage-json: root must be a string")?;
        let storage = ctx.get::<Storage>(STORAGE_SERVICE).ok_or("the storage service is unavailable")?;
        let backend = Arc::new(StorageBackend::Json { root: PathBuf::from(root) });
        let unregister = storage.register("json", backend.clone()).map_err(|error| error.message)?;
        ctx.effect(unregister)?;
        ctx.provide(&backend_service_key("json"), backend, None)?;
        Ok(())
    }
}

/// `@deepseek-ai/dsh-storage-domain` (`inject = ['storage']`): once every
/// routed backend service is present, mounts the `domain` form and provides
/// `storageDomain`.
struct DomainPlugin;

impl Plugin for DomainPlugin {
    fn name(&self) -> &str {
        DOMAIN_PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&[STORAGE_SERVICE])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = DomainConfig::parse(&config)?;
        let services: Vec<String> = config.backends().iter().map(|name| backend_service_key(name)).collect();
        ctx.plugin(
            Arc::new(DomainForm { config }),
            Value::Object(Default::default()),
            crate::plugin_host::context::Scope { inject: services, ..Default::default() },
        )?;
        Ok(())
    }
}

/// `ctx.inject(backendServices, ...)` of the domain plugin.
struct DomainForm {
    config: DomainConfig,
}

impl Plugin for DomainForm {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-storage-domain:facility"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let storage = ctx.get::<Storage>(STORAGE_SERVICE).ok_or("the storage service is unavailable")?;
        let unmount = storage.mount("domain").map_err(|error| error.message)?;
        ctx.effect(unmount)?;
        ctx.provide(DOMAIN_SERVICE, Arc::new(DomainFacility::new(storage, self.config.clone())), None)?;
        Ok(())
    }
}

/// The plugins of this area by package name.
pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        STORAGE_PACKAGE => Some(Arc::new(StoragePlugin)),
        JSON_PACKAGE => Some(Arc::new(JsonPlugin)),
        DOMAIN_PACKAGE => Some(Arc::new(DomainPlugin)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
