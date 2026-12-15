use crate::dump_contracts::{PROFILE_PATCH_FILENAME, PROFILE_ROOT_CONFIG, PROFILE_ROOT_FILENAME};
pub use crate::profile_preflight::patch_inputs::{load_optional_patches, load_overlay_patches, PatchInputError};
use crate::profile_preflight::file_layer;
use crate::package_resources::{official_bundles, CATALOG};
use crate::profile_tree::Tree;
use crate::sqlite_storage::{Database, JournalMode, Unit};
use crate::{profile_compatibility, profile_packages};
use serde_json::{json, Map, Value};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use tempfile::NamedTempFile;

type Patch = Map<String, Value>;

#[derive(Clone)]
pub struct Layer {
    pub package: String,
    pub patches: Vec<Patch>,
}

pub struct DesktopProfile {
    pub launch_environment: crate::launch_environment::HostEnvironment,
    pub layers: Vec<Layer>,
    pub skipped: Vec<(String, String)>,
    pub user: Vec<Patch>,
    pub warnings: Vec<String>,
    composed: Result<Tree, String>,
    sqlite: OnceLock<Result<Database, String>>,
    workspace_unit: Mutex<Option<Unit>>,
    cache_unit: Mutex<Option<Unit>>,
    schedule_unit: Mutex<Option<Unit>>,
}

/// The shell prepares this directory. The Host reads its manifest and overlays
/// after the controller admits the startup attempt.
pub struct PreparedDesktopProfile {
    dir: std::path::PathBuf,
    home: std::path::PathBuf,
    client_version: Option<&'static str>,
}

fn io_error(e: impl std::fmt::Display, path: &Path) -> String {
    format!("{}: {e}", path.display())
}

fn publish(path: &Path, data: &[u8], replace: bool) -> io::Result<()> {
    if !replace && path.try_exists()? {
        return Ok(());
    }
    let mut file = NamedTempFile::new_in(path.parent().expect("profile directory"))?;
    file.write_all(data)?;
    file.as_file().sync_all()?;
    if replace {
        file.persist(path)?;
    } else if let Err(e) = file.persist_noclobber(path) {
        if e.error.kind() != io::ErrorKind::AlreadyExists {
            return Err(e.error);
        }
    }
    Ok(())
}
fn json_file(value: &Value) -> Vec<u8> {
    let mut data = serde_json::to_vec_pretty(value).expect("JSON profile");
    data.push(b'\n');
    data
}

pub(crate) fn init_profile(dir: &Path, name: &str, bundles: &[String]) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| io_error(e, dir))?;
    let base = crate::workspaces::path_units(dir)?;
    let flavor = crate::node_path::Flavor::native();
    let manifest_path = crate::workspaces::input_path(&crate::node_path::generated::profile_manifest(flavor, &base))?;
    let defaults = &CATALOG.profile;
    let name = format!("dsh-profile-{name}");
    let initial =
        json!({"name":name,"private":true,"dependencies":{},"dsh":{"profile":{"bundles":bundles}}});
    let patch = crate::workspaces::input_path(&crate::node_path::generated::profile_patch(flavor, &base))?;
    let workspace = crate::workspaces::input_path(&crate::node_path::generated::profile_workspace(flavor, &base))?;
    for (path, data) in [
        (&manifest_path, json_file(&initial)),
        (&patch, defaults.patch.as_bytes().to_vec()),
        (
            &workspace,
            defaults.workspace.as_bytes().to_vec(),
        ),
    ] {
        publish(path, &data, false).map_err(|e| io_error(e, path))?;
    }
    Ok(())
}

pub(crate) fn profile_bundle_names(
    manifest_path: &Path,
    shipped: Option<&str>,
) -> Result<Vec<String>, String> {
    select_bundle_names(manifest_path, shipped, false)
}

fn select_bundle_names(
    manifest_path: &Path,
    shipped: Option<&str>,
    manifest_locked: bool,
) -> Result<Vec<String>, String> {
    fn read(path: &Path) -> Result<(Map<String, Value>, Vec<String>), String> {
        let bytes = fs::read(path).map_err(|e| {
            format!(
                "dsh: failed to read profile manifest {}: {e}",
                path.display()
            )
        })?;
        let value: Value =
            serde_json::from_str(&String::from_utf8_lossy(&bytes)).map_err(|e| e.to_string())?;
        let Value::Object(manifest) = value else {
            return Err(format!(
                "dsh: profile manifest {} must hold a JSON object",
                path.display()
            ));
        };
        let names = match manifest
            .get("dsh")
            .and_then(|v| v.get("profile"))
            .and_then(|v| v.get("bundles"))
        {
            None | Some(Value::Null) => Vec::new(),
            Some(value) => value
                .as_array()
                .ok_or("dsh.profile.bundles must be an array")?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or("expected profile bundle name")
                })
                .collect::<Result<_, _>>()?,
        };
        Ok((manifest, names))
    }
    let normalize = |names: &[String]| {
        let defaults = official_bundles();
        let mut list = shipped
            .and_then(|key| {
                (defaults
                    .installation_owned_profile_tuples
                    .get(key)
                    .map(Vec::as_slice)
                    == Some(names))
                .then(|| defaults.profile_templates.get(key))
                .flatten()
            })
            .map_or_else(|| names.to_vec(), |template| template.bundles.clone());
        list.retain(|name| !defaults.retired_bundles.contains(name));
        list
    };
    let (_, names) = read(manifest_path)?;
    if normalize(&names) == names {
        return Ok(names);
    }
    // Only a migration writes the manifest. Take the shared writer lock and
    // recompute from the current file so another owner's changes survive.
    let migrate = || {
        let (mut manifest, names) = read(manifest_path)?;
        let normalized = normalize(&names);
        if normalized != names {
            let bundles = manifest
                .get_mut("dsh")
                .and_then(|v| v.get_mut("profile"))
                .and_then(|v| v.get_mut("bundles"))
                .expect("a normalized selection has a bundle list");
            *bundles = Value::Array(normalized.iter().cloned().map(Value::String).collect());
            publish(manifest_path, &json_file(&Value::Object(manifest)), true)
                .map_err(|e| io_error(e, manifest_path))?;
        }
        Ok(normalized)
    };
    if manifest_locked {
        migrate()
    } else {
        crate::atomic_write::with_file_lock(manifest_path, Default::default(), migrate)
    }
}

/// ConfigEditor holds this profile's manifest lock across synchronization, comparison,
/// and commit. readBundlePatches reloads the selected bundles at each of those reads.
pub(crate) fn current_editor_layers(dir: &Path) -> Result<Vec<Layer>, String> {
    let names = select_bundle_names(&dir.join("package.json"), None, true)?;
    let permissions = profile_compatibility::bundle_exemptions(dir, &names);
    let runtime = Value::String(profile_compatibility::runtime_version()?);
    Ok(load_layers(names, dir, &permissions, &runtime).0)
}

pub(crate) fn load_layers(
    names: Vec<String>,
    dir: &Path,
    exemptions: &profile_compatibility::Exemptions,
    runtime: &Value,
) -> (Vec<Layer>, Vec<(String, String)>) {
    let mut layers = Vec::new();
    let mut skipped = Vec::new();
    for name in names {
        match profile_packages::layer(&name, dir, exemptions, runtime) {
            Ok(layer) => layers.push(layer),
            Err(reason) => skipped.push((name, reason)),
        }
    }
    (layers, skipped)
}

impl DesktopProfile {
    pub(crate) fn tree(&self) -> Result<&Tree, String> {
        self.composed.as_ref().map_err(Clone::clone)
    }

    pub fn module_bootstrap(&self) -> Result<Value, String> {
        let mut graph = crate::module_graph::desktop(self.tree()?.rows())?;
        Ok(json!({
            "rev": graph["rev"].take(),
            "release": crate::index_injections::release(),
            "entries": graph["entries"].take(),
            "batches": graph["batches"].take(),
        }))
    }

    pub fn index_injections(
        &self,
        graph: &Value,
    ) -> Result<Vec<crate::index_injections::IndexInjection>, String> {
        crate::index_injections::collect_desktop_owner(self.tree()?.rows(), graph)
    }

    pub fn deepseek_api_key_provider(
        &self, home: &Path, user_home: &Path, welcome: Option<&crate::desktop_welcome::WelcomeHost>,
    ) -> Result<Option<crate::deepseek_messages::DeepSeekApiKeyProvider>, String> {
        let tree = self.tree()?;
        let Some(config) = tree.service_config("@deepseek-ai/dsh-llm-deepseek-api-key")? else {
            return Ok(None);
        };
        if !tree.has_service("@deepseek-ai/dsh-llm")? || !tree.has_service("@deepseek-ai/dsh-deepseek-auth")? {
            return Ok(None);
        }
        let storage = tree.service_config("@deepseek-ai/dsh-credentials-local")?;
        let default = crate::profile_default_model::AgentDefaultModel::mount(
            tree, home, &self.launch_environment.snapshot,
        )?;
        let image_offload = tree.has_service("@deepseek-ai/dsh-compaction-image-offload")?;
        let retry = tree.service_config("@deepseek-ai/dsh-llm-retry")?;
        if let Some(config) = retry {
            if let Some((key, _)) = config.as_object().and_then(|config| config.iter().next()) {
                return Err(if key == "retryPolicy" {
                    "llm-retry: retryPolicy belongs under each provider configuration".into()
                } else {
                    format!("llm-retry: unknown key \"{key}\"")
                });
            }
        }
        let system_prompt = tree.service_config("@deepseek-ai/dsh-system-prompt")?
            .map(|config| serde_json::from_value(if config.is_null() { json!({}) } else { config.clone() }))
            .transpose()
            .map_err(|error| format!("System prompt configuration: {error}"))?;
        let working_directory = tree.service_config("@deepseek-ai/dsh-working-directory")?
            .map(|config| -> Result<crate::wire::WireText, String> {
                let raw = &config["defaultDirectory"];
                let cwd = if raw.is_null() || raw["__jsExpr"].as_str() == Some("process.cwd()") {
                    let launch = std::env::current_dir().map_err(|error| error.to_string())?;
                    crate::wire::WireText(crate::workspaces::path_units(&launch)?)
                } else {
                    raw.as_str().ok_or("working-directory: defaultDirectory must be a path")?.into()
                };
                if !crate::session_files::absolute(&cwd) || cwd.0.contains(&0) {
                    return Err("working-directory: defaultDirectory must be absolute".into());
                }
                Ok(cwd)
            })
            .transpose()?;
        let local = tree.has_service("@deepseek-ai/dsh-fs-local")?;
        let sandbox = tree.has_service("@deepseek-ai/dsh-fs-sandbox")?;
        // The sandbox provider inherits local reads; its overrides guard mutations.
        let local_files = if system_prompt.is_some() && working_directory.is_some()
            && local != sandbox
            && (!sandbox || tree.has_service("@deepseek-ai/dsh-sandbox-policy")?)
            && tree.supports_native_file_scope()
            && !tree.has_service("@deepseek-ai/dsh-fs-ssh")?
            && tree.has_service("@deepseek-ai/dsh-tools")?
            && tree.has_service("@deepseek-ai/dsh-tool-registry-native")?
            && !tree.has_service("@deepseek-ai/dsh-tool-registry-ptc")?
        {
            let limit = tree.service_config("@deepseek-ai/dsh-agent-loop")?
                .and_then(|cfg| cfg.get("maxParallelToolCalls"))
                .map(|value| value.as_u64().and_then(|n| usize::try_from(n).ok()).filter(|&n| n > 0)
                    .ok_or("agent-loop: maxParallelToolCalls must be a positive integer"))
                .transpose()?.unwrap_or(crate::scalar_declarations::port_batch_56bc61713d38::C_DEFAULT_MAX_PARALLEL_TOOL_CALLS as usize);
            match tree.service_config("@deepseek-ai/dsh-tool-fs")? {
                Some(config) => {
                    let read = crate::read_tool::native::configure(config)?;
                    let image = config.get("readImage")
                        .map(|value| value.as_bool().ok_or("tool-fs: readImage must be boolean"))
                        .transpose()?.unwrap_or(true);
                    crate::live_agents::tools::LocalFiles::new(read, image, user_home.to_owned(), limit)?
                }
                None => None,
            }
        } else {
            None
        };
        crate::deepseek_messages::DeepSeekApiKeyProvider::mount(
            config, storage, welcome.and_then(|host| host.credential_store()), home, self.launch_environment.snapshot.clone(),
        ).map(|provider| Some(provider.with_default_model(default).with_image_offload(image_offload)
            .with_system_prompt(system_prompt).with_working_directory(working_directory)
            .with_local_files(local_files).with_retry_enabled(retry.is_some())))
            .map_err(|error| error.to_string())
    }

    pub fn tool_result_limit(&self) -> Result<Option<usize>, String> {
        let Some(raw) = self.tree()?.service_config("@deepseek-ai/dsh-client-ui-trajectory")? else {
            return Ok(None);
        };
        let values = crate::plugin_config::resolve(
            "packages/client/ui-trajectory/src/index.ts", "SessionToolResults.Config",
            (!raw.is_null()).then_some(raw),
        )?.ok_or("Missing trajectory tool result configuration")?;
        let max = values["maxResultsPerSession"].as_f64()
            .ok_or("Invalid trajectory tool result retention limit")?;
        Ok(Some(max as usize))
    }

    pub fn gateway_stream_services(&self) -> Result<(bool, bool), String> {
        crate::index_injections::gateway_stream_services(self.tree()?.rows())
    }

    pub fn theme_bootstrap(&self) -> Result<Option<Value>, String> {
        let Some(raw) = self.tree()?.service_config("@deepseek-ai/dsh-client-ui-theme")? else {
            return Ok(None);
        };
        crate::plugin_config::desktop_synced("packages/client/ui-theme/src/index.ts", Some(raw))
    }

    pub fn native_theme_preference(&self) -> Result<Option<crate::desktop_theme::Preference>, String> {
        let tree = self.tree()?;
        if !tree.has_service("@deepseek-ai/dsh-settings")? {
            return Err("desktop welcome: missing settings namespaces".into());
        }
        let raw = tree.service_config_for_entry("@deepseek-ai/dsh-client-ui-theme", Some("ui-theme"))?;
        let Some(raw) = raw else { return Ok(None) };
        let config = crate::plugin_config::desktop_synced("packages/client/ui-theme/src/index.ts", Some(raw))?;
        crate::desktop_theme::preference(config.as_ref().and_then(|c| c.get("preference"))).map(Some)
    }

    pub fn locale_preference(&self) -> Result<Option<String>, String> {
        let tree = self.tree()?;
        if !tree.has_service("@deepseek-ai/dsh-settings")? {
            return Err("desktop welcome: missing settings namespaces".into());
        }
        let invalid = "desktop welcome: invalid locale preference";
        let config = tree.service_config_for_entry("@deepseek-ai/dsh-client-locale", Some("locale"))?
            .ok_or(invalid)?;
        let effective = crate::plugin_config::active_settings(
            "packages/client/locale/src/index.ts", Some(config),
        )?.ok_or(invalid)?;
        effective.get("preference").map(|value| {
            value.as_str().map(str::to_owned).ok_or_else(|| invalid.to_owned())
        }).transpose()
    }

    fn rooted_config(
        home: &Path,
        input: &Value,
        directory: &str,
        source: &str,
    ) -> Result<(Value, std::path::PathBuf), String> {
        let marker = format!("dshHomePath('{directory}')");
        let mut config = input.clone();
        let expression = config
            .get("root")
            .and_then(|field| field.get("__jsExpr"))
            .and_then(Value::as_str);
        let resolved = if expression == Some(marker.as_str()) {
            let path = home.join(directory);
            config["root"] = Value::String(path.to_string_lossy().into_owned());
            Some(path)
        } else {
            None
        };
        let config = crate::plugin_config::resolve(source, "Config", Some(&config))?
            .ok_or("Missing storage configuration")?;
        let root = match resolved {
            Some(path) => path,
            None => config["root"]
                .as_str()
                .ok_or("Missing storage root")?
                .into(),
        };
        Ok((config, root))
    }

    fn domain_storage(
        &self,
        home: &Path,
        name: &str,
    ) -> Result<crate::projection_cache::DomainStorage, String> {
        use crate::projection_cache::DomainStorage;
        let tree = self.tree()?;
        let domain = tree
            .service_config("@deepseek-ai/dsh-storage-domain")?
            .ok_or("Storage domain is disabled")?;
        let domain = crate::plugin_config::resolve(
            "packages/storage/storage-domain/src/index.ts",
            "Config",
            Some(domain),
        )?
        .ok_or("Missing storage domain configuration")?;
        match domain["routes"]
            .get(name)
            .filter(|v| !v.is_null())
            .unwrap_or(&domain["backend"])
            .as_str()
        {
            Some("json") => {
                let backend = tree
                    .service_config("@deepseek-ai/dsh-storage-json")?
                    .ok_or("JSON storage is disabled")?;
                let (_, root) = Self::rooted_config(
                    home,
                    backend,
                    "storages",
                    "packages/storage/storage-json/src/index.ts",
                )?;
                Ok(DomainStorage::Json(root))
            }
            Some("sqlite") => {
                let backend = tree
                    .service_config("@deepseek-ai/dsh-storage-sqlite")?
                    .ok_or("SQLite storage is disabled")?;
                let backend = crate::plugin_config::resolve(
                    "packages/storage/storage-sqlite/src/index.ts",
                    "Config",
                    Some(backend),
                )?
                .ok_or("Missing SQLite storage configuration")?;
                let path = backend["path"]
                    .as_str()
                    .ok_or("Unsupported SQLite storage path expression")?;
                let mode = backend["journalMode"]
                    .as_str()
                    .and_then(JournalMode::parse)
                    .ok_or("Unsupported SQLite journal mode")?;
                let db = self
                    .sqlite
                    .get_or_init(|| Database::open(path, mode).map_err(|e| e.to_string()))
                    .as_ref()
                    .map_err(Clone::clone)?;
                type OpenUnit = fn(&Database) -> Result<Unit, crate::sqlite_storage::StorageError>;
                let (slot, open): (_, OpenUnit) = match name {
                    crate::sqlite_storage::WORKSPACE => (
                        &self.workspace_unit,
                        Database::workspace,
                    ),
                    crate::projection_cache::DOMAIN => (
                        &self.cache_unit,
                        crate::projection_cache::open_sqlite_unit,
                    ),
                    crate::schedule_activity::DOMAIN => (
                        &self.schedule_unit,
                        crate::schedule_activity::open_sqlite_unit,
                    ),
                    _ => return Err(format!("Missing SQLite domain descriptor for {name}")),
                };
                let mut slot = slot.lock().map_err(|e| e.to_string())?;
                if let Some(unit) = slot.as_ref() {
                    return Ok(DomainStorage::MountedSqlite(unit.clone()));
                }
                let unit =
                    open(db).map_err(|e: crate::sqlite_storage::StorageError| e.to_string())?;
                *slot = Some(unit.clone());
                Ok(DomainStorage::MountedSqlite(unit))
            }
            _ => Err(format!("Unsupported storage backend for {name}")),
        }
    }

    pub fn workspace_file(&self, home: &Path) -> Result<crate::workspaces::WorkspaceFile, String> {
        use crate::{projection_cache::DomainStorage, workspaces::WorkspaceFile};
        match self.domain_storage(home, "workspace")? {
            DomainStorage::Json(root) => Ok(WorkspaceFile::Json(root.join("workspace.json"))),
            DomainStorage::Sqlite(path) => Ok(WorkspaceFile::Sqlite(path)),
            DomainStorage::MountedSqlite(unit) => Ok(WorkspaceFile::MountedSqlite(unit)),
        }
    }

    pub fn projection_registry(
        &self,
    ) -> Result<Option<crate::projection_cache::ProjectionRegistry>, String> {
        let tree = self.tree()?;
        if !tree.has_service("@deepseek-ai/dsh-session-projection")? {
            return Ok(None);
        }
        let registry = crate::projection_cache::ProjectionRegistry::configured(|owner| {
            tree.has_service(owner).unwrap_or(false)
        });
        // A Host that mounts `dsh-subagent` also has its `subagent` identity
        // projection, which parent-addressed history pages admit by.
        Ok(Some(if tree.has_service("@deepseek-ai/dsh-subagent")? {
            crate::plugins::subagent::session_host_binding::with_identity_unit(registry)
        } else {
            registry
        }))
    }

    /// The `@deepseek-ai/dsh-session-query-sqlite` config object, or `None` when the
    /// profile does not mount the search engine. A `dshHomePath('<file>')` path
    /// resolves under `home`; validation is the engine's own (`Config::resolve`).
    pub fn session_search_config(
        &self,
        home: &Path,
    ) -> Result<Option<serde_json::Map<String, Value>>, String> {
        let Some(raw) = self.tree()?.service_config("@deepseek-ai/dsh-session-query-sqlite")? else {
            return Ok(None);
        };
        let mut config = match raw {
            Value::Null => serde_json::Map::new(),
            Value::Object(map) => map.clone(),
            _ => return Err("Invalid session search configuration".into()),
        };
        let expression = config
            .get("path")
            .and_then(|field| field.get("__jsExpr"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Some(expression) = expression {
            let file = expression
                .strip_prefix("dshHomePath('")
                .and_then(|rest| rest.strip_suffix("')"))
                .ok_or("Unsupported session search path expression")?;
            config.insert("path".into(), Value::String(home.join(file).to_string_lossy().into_owned()));
        }
        Ok(Some(config))
    }

    pub fn session_store(
        &self,
        home: &Path,
    ) -> Result<std::sync::Arc<dyn crate::session_files::SessionReader>, String> {
        let (files, segmented) = self.session_files(home)?;
        match segmented {
            Some(config) => Ok(std::sync::Arc::new(
                crate::sqlite_sessions::SqliteSessions::new(files, &config)?,
            )),
            None => Ok(std::sync::Arc::new(files)),
        }
    }

    /// The JSONL Session files as the concrete store the plugin root's
    /// `sessionPersistence` shares with the Host (`desktop_root`); `None`
    /// for the segmented SQLite store, whose package has no plugin-host port.
    pub fn jsonl_session_store(
        &self,
        home: &Path,
    ) -> Result<Option<std::sync::Arc<crate::session_files::SessionStore>>, String> {
        let (files, segmented) = self.session_files(home)?;
        Ok(segmented.is_none().then(|| std::sync::Arc::new(files)))
    }

    /// The configured Session files, and the SQLite store's config when the
    /// segmented provider is the one enabled.
    fn session_files(
        &self,
        home: &Path,
    ) -> Result<(crate::session_files::SessionStore, Option<Value>), String> {
        use crate::session_files::{Encoding, SessionStore};
        let tree = self.tree()?;
        let jsonl = tree.service_config("@deepseek-ai/dsh-session-persistence-jsonl")?;
        let sqlite = tree.service_config("@deepseek-ai/dsh-session-persistence-sqlite")?;
        let (config, segmented) = match (jsonl, sqlite) {
            (Some(c), None) => (c, false),
            (None, Some(c)) => (c, true),
            (None, None) => return Err("Session persistence is disabled".into()),
            (Some(_), Some(_)) => {
                return Err("Multiple Session persistence providers are enabled".into())
            }
        };
        let source = if segmented {
            "packages/session/session-persistence-sqlite/src/index.ts"
        } else {
            "packages/session/session-persistence-jsonl/src/index.ts"
        };
        let (config, root) = Self::rooted_config(home, config, "sessions", source)?;
        let encoding = match config["compression"].as_str() {
            Some("zstd") => Encoding::Zstd,
            Some("none") => Encoding::Plain,
            _ => return Err("Unsupported JSONL compression".into()),
        };
        // Listing still serves the physical header if the optional projection service is unavailable.
        let cache = if tree
            .has_service("@deepseek-ai/dsh-session-projection-cache")
            .unwrap_or(false)
        {
            self.domain_storage(home, crate::projection_cache::DOMAIN)
                .ok()
                .zip(self.projection_registry().ok().flatten())
                .map(|(backend, units)| {
                    crate::projection_cache::ProjectionCache::from_registry(backend, units)
                })
        } else {
            None
        };
        let files = SessionStore {
            root,
            encoding,
            cache,
        };
        Ok((files, segmented.then_some(config)))
    }
    /// Compose the read side only when the effective primary context has one
    /// known native filesystem owner. Remote or plugin-owned mappings must be
    /// supplied by those providers rather than interpreting their paths here.
    pub fn file_drag_host(
        &self,
        home: &Path,
        os_home: &Path,
        store: Result<std::sync::Arc<dyn crate::session_files::SessionReader>, String>,
    ) -> Result<crate::drag_resource::DragHost, String> {
        use crate::drag_resource::DragHost;
        let tree = self.tree()?;
        if !tree.supports_native_file_scope() {
            return Err("File access unavailable".into());
        }
        for required in [
            "@deepseek-ai/dsh-api-workspace-files",
            "@deepseek-ai/dsh-session",
            "@deepseek-ai/dsh-typert-registry",
            "@deepseek-ai/dsh-session-projection",
        ] {
            if !tree.has_service(required)? {
                return Err("File access unavailable".into());
            }
        }
        let local = tree.has_service("@deepseek-ai/dsh-fs-local")?;
        let sandbox = tree.has_service("@deepseek-ai/dsh-fs-sandbox")?;
        if local == sandbox || tree.has_service("@deepseek-ai/dsh-fs-ssh")? {
            return Err("File access unavailable".into());
        }
        let provider = if sandbox {
            "@deepseek-ai/dsh-fs-sandbox"
        } else {
            "@deepseek-ai/dsh-fs-local"
        };
        let fs_config = tree
            .service_config(provider)?
            .ok_or("File access unavailable")?;
        if !fs_config.is_null() && !fs_config.is_object() {
            return Err("Invalid filesystem configuration".into());
        }
        let cwd = &fs_config["cwd"];
        if !cwd.is_null() && !cwd.is_string() && cwd["__jsExpr"].as_str() != Some("process.cwd()") {
            return Err("Unresolved filesystem base directory".into());
        }
        // LocalFileSystem rejects its configuration before publishing the read provider.
        // V8 String::kMaxLength is the smaller of Node's two allocation bounds.
        let max_string_bytes = if usize::BITS == 32 {
            (1u64 << 28) - 16
        } else {
            (1u64 << 29) - 24
        };
        if let Some(limit) = fs_config.get("diffBasisMaxBytes").filter(|v| !v.is_null()) {
            if !limit
                .as_f64()
                .is_some_and(|n| n.fract() == 0.0 && (1.0..=max_string_bytes as f64).contains(&n))
            {
                return Err("Invalid fs-local diffBasisMaxBytes".into());
            }
        }
        let file_service = tree
            .service_config("@deepseek-ai/dsh-api-workspace-files")?
            .unwrap();
        crate::plugin_config::resolve(
            "packages/api/workspace-files/src/index.ts",
            "WorkspaceFiles.Config",
            Some(file_service),
        )?;

        let project = crate::desktop_ownership::DesktopPaths::from_home(home).profile;
        let raw = tree
            .service_config("@deepseek-ai/dsh-sandbox-policy")?
            .ok_or("File access unavailable")?;
        let mut config = raw.clone();
        if config["workspaceRoot"]["__jsExpr"].as_str() == Some("process.cwd()") {
            config.as_object_mut().unwrap().remove("workspaceRoot");
        }
        if config["mode"]["__jsExpr"].as_str()
            == Some("process.env.DSH_PERMISSION_MODE ?? 'workspace-write'")
        {
            let mode = self.launch_environment.snapshot.get("DSH_PERMISSION_MODE");
            config["mode"] = Value::from(mode.map(|v| v.value).unwrap_or("workspace-write"));
        }
        let config = crate::plugin_config::resolve(
            "packages/sandbox/sandbox-policy/src/index.ts",
            "SandboxPolicyService.Config",
            Some(&config),
        )?
        .ok_or("Missing sandbox policy")?;
        let valid = |path: &str| {
            !path.contains('\0')
                && crate::session_files::absolute(&crate::wire::WireText::from(path))
        };
        let fallback = match config["workspaceRoot"].as_str() {
            None => project,
            Some(path) if valid(path) => std::path::PathBuf::from(path),
            Some(_) => return Err("Invalid sandbox policy workspace root".into()),
        };
        if config["additionalWritableRoots"]
            .as_array()
            .is_some_and(|roots| roots.iter().any(|r| !r.as_str().is_some_and(valid)))
        {
            return Err("Invalid additional sandbox policy directory".into());
        }
        let directory_projection = tree
            .service_config("@deepseek-ai/dsh-working-directory")?
            .is_some_and(|cfg| {
                cfg["defaultDirectory"].is_null()
                    || cfg["defaultDirectory"].as_str().is_some_and(valid)
                    || cfg["defaultDirectory"]["__jsExpr"].as_str() == Some("process.cwd()")
            })
            && tree.has_service("@deepseek-ai/dsh-system-prompt")?;
        let has_store = tree.has_service("@deepseek-ai/dsh-session-persistence-jsonl")?
            || tree.has_service("@deepseek-ai/dsh-session-persistence-sqlite")?;
        Ok(DragHost::new(
            if has_store { Some(store?) } else { None },
            fallback,
            os_home.to_owned(),
            directory_projection,
        ))
    }

    pub fn document_files(
        &self, host: crate::drag_resource::DragHost, resources: &Path,
    ) -> Result<std::sync::Arc<crate::workspace_files::OfficeWorkspaceFiles>, String> {
        let tree = self.tree()?;
        let raw = tree.service_config("@deepseek-ai/dsh-api-workspace-files")?
            .ok_or("Workspace files are disabled")?;
        let config = crate::plugin_config::resolve("packages/api/workspace-files/src/index.ts",
            "WorkspaceFiles.Config", Some(raw))?.ok_or("Missing file read limits")?;
        let limit = |name: &str| config[name].as_f64().map(|n| n as u64).ok_or("Invalid file limit");
        // A remapped or remote process provider owns its execution world. A local
        // packaged executable can run only for the matching local filesystem.
        let subprocess = "@deepseek-ai/dsh-subprocess-local";
        let local_process = tree.supports_native_document_scope(Some(("subprocess", subprocess)))
            && matches!(tree.has_service(subprocess), Ok(true))
            && matches!(tree.has_service("@deepseek-ai/dsh-subprocess-ssh"), Ok(false));
        let executable = (cfg!(windows) && local_process).then(|| resources.join("ripgrep/bin/rg.exe"));
        let limits = serde_json::from_value(config["search"].clone()).map_err(|e| e.to_string())?;
        let files = crate::workspace_files::OfficeWorkspaceFiles::new(
            host, limit("maxBytes")?, limit("maxFileBytes")?,
        )?.with_max_lines(config["maxLines"].as_f64().ok_or("Invalid file line limit")?)?
            .with_max_entries(config["maxEntries"].as_f64().ok_or("Invalid directory entry limit")?)?
            .with_search(limits, executable)?;
        Ok(std::sync::Arc::new(files))
    }

    pub fn office_preview(
        &self, home: &Path, resources: &Path,
        files: Option<std::sync::Arc<crate::workspace_files::OfficeWorkspaceFiles>>,
    ) -> Result<crate::office_preview::OfficePreview, String> {
        use crate::office_kit_engine::NativeKitRenderer;
        use crate::office_preview::{OfficePreview, WorkspaceFiles};
        use std::sync::Arc;
        let tree = self.tree()?;
        if !tree.supports_native_document_scope(Some(("officeKit", "@deepseek-ai/dsh-office-kit"))) {
            return Err("Unresolved Office service ownership".into());
        }
        let raw = tree.service_config("@deepseek-ai/dsh-office-kit")?.ok_or("Office provider is disabled")?;
        let config = crate::plugin_config::office_profile(raw, home)?;
        let limits = serde_json::from_value(config.clone()).map_err(|e| e.to_string())?;
        let options = serde_json::from_value(config).map_err(|e| e.to_string())?;
        OfficePreview::new(files.map(|f| f as Arc<dyn WorkspaceFiles>),
            Arc::new(NativeKitRenderer::new(resources.join("office-kit"), options)), limits)
    }

    pub fn attachment_root(
        &self, home: &Path, os_home: &Path,
    ) -> Result<std::path::PathBuf, String> {
        let (home, _) = self.attachment_config(home, os_home)?;
        Ok(home.join("attachments").join("v1"))
    }

    pub fn attachment_store(
        &self, home: &Path, os_home: &Path,
    ) -> Result<crate::attachment_store::LocalAttachments, String> {
        use crate::raster::{Settings, request::ResizePolicy};
        use crate::wire::WireNumber;

        let (home, config) = self.attachment_config(home, os_home)?;
        let integer = |name: &str, fallback: f64| -> Result<WireNumber, String> {
            let value = match config.get(name) {
                Some(value) => value.as_f64().ok_or_else(|| format!("attachment-local: invalid {name}"))?,
                None => fallback,
            };
            WireNumber::from_finite(value)
                .filter(|n| n.get() >= 1.0 && n.get().fract() == 0.0)
                .ok_or_else(|| format!("attachment-local: {name} must be a positive integer"))
        };
        let mut settings = Settings::default();
        let limits = &mut settings.limits;
        limits.f_maxImageBytes = integer("maxImageBytes", limits.f_maxImageBytes.get())?;
        limits.f_maxImagesPerMessage = integer("maxImagesPerMessage", limits.f_maxImagesPerMessage.get())?;
        limits.f_maxMessageImageBytes = integer("maxMessageImageBytes", limits.f_maxMessageImageBytes.get())?;
        limits.f_maxImagePixels = integer("maxImagePixels", limits.f_maxImagePixels.get())?;
        limits.f_maxImageDimension = integer("maxImageDimension", limits.f_maxImageDimension.get())?;
        let normal = &mut settings.policy;
        normal.max_pixels = integer("normalizedImageMaxPixels", normal.max_pixels)?.get();
        normal.max_dimension = integer("normalizedImageMaxDimension", normal.max_dimension)?.get();
        normal.max_bytes = integer("normalizedImageMaxBytes", normal.max_bytes)?.get();
        let concurrency = integer("imageCompressionConcurrency", crate::raster::DEFAULT_CONCURRENCY as f64)?.get();
        if concurrency > crate::raster::MAX_CONCURRENCY as f64 {
            return Err(format!("attachment-local: imageCompressionConcurrency must be an integer from 1 through {}", crate::raster::MAX_CONCURRENCY));
        }
        let mut request = ResizePolicy::default();
        if let Some(value) = config.get("requestImageMinShrinkFactor") {
            request.min_shrink_factor = value.as_f64().ok_or("attachment-local: invalid requestImageMinShrinkFactor")?;
        }
        if let Some(value) = config.get("requestImageByteHeadroom") {
            request.byte_headroom = value.as_f64().ok_or("attachment-local: invalid requestImageByteHeadroom")?;
        }
        crate::attachment_store::LocalAttachments::with_request_settings(
            home.join("attachments").join("v1"), home.join("cache").join("attachments"),
            settings, concurrency as usize, request,
        ).map_err(|error| error.to_string())
    }

    fn attachment_config(
        &self, home: &Path, os_home: &Path,
    ) -> Result<(std::path::PathBuf, Value), String> {
        let tree = self.tree()?;
        let config = tree
            .service_config("@deepseek-ai/dsh-attachment-local")?
            .ok_or("Local attachment storage is disabled")?;
        let config = crate::plugin_config::resolve(
            "packages/attachment/attachment-local/src/index.ts",
            "LocalAttachmentStore.Config",
            Some(config),
        )?
        .ok_or("Missing local attachment configuration")?;
        let resolved = match config.get("dshHome") {
            None | Some(Value::Null) => home.to_path_buf(),
            Some(value) => crate::home_paths::resolve_home(
                os_home,
                Some(Path::new(
                    value
                        .as_str()
                        .ok_or("Unsupported attachment home expression")?,
                )),
                None,
            )?,
        };
        Ok((resolved, config))
    }

    pub fn session_controller(&self) -> Result<(), String> {
        if self
            .tree()?
            .has_service("@deepseek-ai/dsh-api-session-controller")?
        {
            Ok(())
        } else {
            Err("The desktop profile has no active session controller".into())
        }
    }

    pub fn has_session_service(&self) -> Result<bool, String> {
        self.tree()?.has_service("@deepseek-ai/dsh-session")
    }

    pub fn session_title_max_bytes(&self) -> Result<Option<usize>, String> {
        let Some(config) = self.tree()?.service_config("@deepseek-ai/dsh-session-title")? else {
            return Ok(None);
        };
        let config = crate::plugin_config::resolve(
            "packages/session/session-title/src/index.ts",
            "SessionTitleService.Config",
            Some(config),
        )?.ok_or("Missing Session title configuration")?;
        let max = config.get("maxTitleBytes").and_then(serde_json::Value::as_f64)
            .and_then(crate::session_files::format_count)
            .filter(|&value| value > 0)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or("Invalid Session title byte limit")?;
        if config.get("fallbackMaxBytes").and_then(serde_json::Value::as_f64)
            .is_some_and(|fallback| fallback > max as f64)
        {
            return Err("session-title: fallbackMaxBytes must not exceed maxTitleBytes".into());
        }
        Ok(Some(max))
    }

    pub fn has_agent_service(&self) -> Result<bool, String> {
        self.tree()?.has_service("@deepseek-ai/dsh-agent")
    }

    pub fn schedule_activity(
        &self,
        home: &Path,
    ) -> Result<Option<crate::schedule_activity::ScheduleActivity>, String> {
        use crate::schedule_activity::{ScheduleActivity, ScheduleConfig, DOMAIN};
        let Some(config) = self.tree()?.service_config("@deepseek-ai/dsh-schedule")? else {
            return Ok(None);
        };
        let config = ScheduleConfig::from_profile(config)?;
        self.domain_storage(home, DOMAIN)
            .and_then(|storage| ScheduleActivity::from_storage(storage, config))
            .map(Some)
    }

    pub fn local_jobs_config(&self) -> Result<Option<crate::local_jobs::JobConfig>, String> {
        self.tree()?.service_config("@deepseek-ai/dsh-jobs-local")?
            .map(crate::local_jobs::JobConfig::from_profile)
            .transpose()
    }

    pub fn documents_policy(&self) -> Result<crate::documents::DocumentsPolicy, String> {
        let config = self
            .tree()?
            .service_config("@deepseek-ai/dsh-api-workspace-controller")?
            .ok_or("The desktop profile has no active workspace controller")?;
        crate::documents::DocumentsPolicy::from_config(config)
    }

    pub fn workspace_services(&self) -> Result<(), String> {
        let tree = self.tree()?;
        for name in [
            "@deepseek-ai/dsh-workspace",
            "@deepseek-ai/dsh-api-workspace-controller",
        ] {
            if !tree.has_service(name)? {
                return Err(format!("Desktop profile has no active {name} service"));
            }
        }
        Ok(())
    }

    pub fn open_for_host(home: &Path) -> Result<Self, String> {
        PreparedDesktopProfile::prepare(home)?.start()
    }

    pub fn open(home: &Path) -> Result<Self, String> {
        PreparedDesktopProfile::prepare(home)?.load()
    }
}

impl PreparedDesktopProfile {
    pub fn prepare(home: &Path) -> Result<Self, String> {
        let paths=crate::desktop_ownership::DesktopPaths::from_home(home);
        let dir=paths.profile.clone();
        let manifest_path = dir.join("package.json");
        crate::desktop_ownership::with_profile_lock(&paths, || {
            crate::package_resources::validate_desktop_release()?;
            crate::atomic_write::with_file_lock(&manifest_path, Default::default(), || {
                crate::desktop_recovery::migrate_workspace(&dir)?;
                init_profile(
                    &dir,
                    "desktop",
                    &official_bundles().profile_templates["web"].bundles,
                )?;
                crate::config_dump::remove_owned_links(&dir).map_err(|e| io_error(e, &dir))
            })
        })?;
        Ok(Self { dir, home: home.to_owned(), client_version: None })
    }

    pub fn with_client_version(mut self, client_version: &'static str) -> Self {
        self.client_version = Some(client_version);
        self
    }

    pub fn start(self) -> Result<DesktopProfile, String> {
        self.start_for_host().map_err(|error|error.to_string())
    }

    pub fn start_for_host(self) -> Result<DesktopProfile, crate::desktop_backend::BackendFailure> {
        self.start_with_report(&mut |chunk| eprint!("{chunk}"))
    }

    fn start_with_report(self, report: &mut dyn FnMut(&str)) -> Result<DesktopProfile, crate::desktop_backend::BackendFailure> {
        use crate::desktop_backend::BackendFailure;
        let root = self.dir.join(PROFILE_ROOT_FILENAME);
        let mut profile = self.load_reporting(report).map_err(BackendFailure::error)?;
        let tree = profile.composed.as_mut().map_err(|message|
            BackendFailure::boot_plugin_failure("dsh", BackendFailure::error(message.clone())))?;
        let path = crate::wire::WireText(crate::workspaces::path_units(&root).map_err(BackendFailure::error)?);
        crate::startup_entry_audit::mount_root(tree, &root, &path)?;
        if let Some(warning) = crate::startup_entry_audit::audit(tree, path)? {
            report(&format!("{warning}\n"));
            profile.warnings.push(warning);
        }
        Ok(profile)
    }

    fn load(self) -> Result<DesktopProfile, String> {
        self.load_reporting(&mut |_| {})
    }

    fn load_reporting(self, report: &mut dyn FnMut(&str)) -> Result<DesktopProfile, String> {
        let Self { dir, home, client_version } = self;
        let names = profile_bundle_names(&dir.join("package.json"), None)?;
        let patch = dir.join(PROFILE_PATCH_FILENAME);
        let bundle_exemptions = profile_compatibility::bundle_exemptions(&dir, &names);
        let runtime = Value::String(profile_compatibility::runtime_version()?);
        let (layers, skipped) = load_layers(names, &dir, &bundle_exemptions, &runtime);
        let user = file_layer(&patch, true, "overlay")?.map(|l| l.patches).unwrap_or_default();
        for message in crate::startup_entry_audit::skipped_messages(&skipped) {
            report(&message);
        }
        let mut inherited: Vec<_> = std::env::vars_os().collect();
        if let Some(version) = client_version {
            inherited.retain(|(name, _)| {
                let key = std::ffi::OsStr::new("DSH_CLIENT_VERSION");
                if cfg!(windows) { !name.eq_ignore_ascii_case(key) } else { name != key }
            });
            inherited.push(("DSH_CLIENT_VERSION".into(), version.into()));
        }
        let launch_environment = crate::launch_environment::HostEnvironment::from_inherited(
            "dsh", &dir, &home, inherited, |line| eprint!("{line}"),
        )?;
        let root = dir.join(PROFILE_ROOT_FILENAME);
        publish(&root, PROFILE_ROOT_CONFIG.as_bytes(), true).map_err(|e| io_error(e, &root))?;
        let home_layer = file_layer(&home.join(PROFILE_PATCH_FILENAME), true, "patches")?;
        let telemetry = launch_environment.snapshot.get("DSH_TELEMETRY_DISABLED")
            .map(|item| std::ffi::OsStr::new(item.value));
        let mut warnings = Vec::new();
        let mut composed = crate::profile_editor::compose(
            &layers, &user, home_layer.as_ref().map_or(&[], |layer| layer.patches.as_slice()),
            &[], telemetry,
        ).map(|(_, tree)| tree);
        if let Ok(tree) = &mut composed {
            let mut warn = |line: String| {
                report(&format!("{line}\n"));
                warnings.push(line);
            };
            tree.warnings.drain(..).for_each(&mut warn);
            let result = crate::profile_preflight::check(tree, &dir, &runtime, &mut warn);
            if let Err(error) = result {
                composed = Err(error);
            }
        }
        Ok(DesktopProfile {
            launch_environment,
            composed,
            sqlite: OnceLock::new(),
            workspace_unit: Mutex::new(None),
            cache_unit: Mutex::new(None),
            schedule_unit: Mutex::new(None),
            warnings,
            layers,
            skipped,
            user,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_build_version_reaches_the_host_and_its_children() {
        use crate::launch_environment::Source;
        use std::ffi::OsStr;

        let home = tempfile::tempdir().unwrap();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        let env_file = prepared.dir.join(".env");
        let profile = prepared.with_client_version("1.2.3-port").load().unwrap();
        let entry = profile.launch_environment.snapshot.get("DSH_CLIENT_VERSION").unwrap();
        assert_eq!(entry.source, Source::Process);
        assert_eq!(entry.value, "1.2.3-port");
        let mut child = std::process::Command::new("fixture-command");
        profile.launch_environment.configure_child(&mut child);
        assert_eq!(child.get_envs().find(|(name, _)| *name == "DSH_CLIENT_VERSION"),
            Some((OsStr::new("DSH_CLIENT_VERSION"), Some(OsStr::new("1.2.3-port")))));
        // Only the launching environment may set it: a profile `.env` that
        // does is refused (app-boot readEnvLayer, `DSH_` is bootstrap-only).
        fs::write(&env_file, "DSH_CLIENT_VERSION=profile-value\n").unwrap();
        let refused = PreparedDesktopProfile::prepare(home.path()).unwrap().with_client_version("1.2.3-port").load().err().unwrap();
        assert!(refused.contains(&format!("{} sets \"DSH_CLIENT_VERSION\", which only the launching environment may set", env_file.display())), "{refused}");
        assert!(refused.ends_with("export DSH_CLIENT_VERSION instead of putting it in a .env file"), "{refused}");
    }

    #[test]
    fn home_overlay_scalars_reach_the_mounted_configuration_with_js_number_semantics() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"), "{}").unwrap();
        fs::write(dir.join(PROFILE_PATCH_FILENAME), "- insert:\n  - id: sample\n    name: fixture-scalar\n").unwrap();
        let overlay = home.path().join(PROFILE_PATCH_FILENAME);
        fs::write(&overlay, "- id: sample\n  config:\n    count: 9007199254740993\n    label: 0x+ff\n").unwrap();
        let profile = DesktopProfile::open_for_host(home.path()).unwrap();
        let config = profile.tree().unwrap().service_config("fixture-scalar").unwrap().unwrap();
        assert_eq!(crate::entry_yaml::snapshot(config), r#"{"count":9007199254740992,"label":"0x+ff"}"#);
        fs::write(&overlay, "- id: sample\n  config: !!float 1\n").unwrap();
        let failed = PreparedDesktopProfile::prepare(home.path()).unwrap().start_for_host().err().unwrap();
        assert!(failed.message_string().contains("YAMLWarning: Unresolved tag: tag:yaml.org,2002:float"));
    }

    #[test]
    fn row_admission_reads_grants_after_bundle_selection_and_patch_composition() {
        let version = profile_compatibility::runtime_version().unwrap();
        for initial_grant in [false, true] {
            let home = tempfile::tempdir().unwrap();
            let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
            let package = dir.join("node_modules/fixture-compat");
            fs::create_dir_all(&package).unwrap();
            fs::write(package.join("package.json"), json_file(&json!({
                "name":"fixture-compat","version":"1.0.0","engines":{"dsh":"<0.0.0"},"dsh":{"bundle":{"patch":[]}}
            }))).unwrap();
            fs::write(dir.join("package.json"), json_file(&json!({
                "dsh":{"profile":{"bundles":["fixture-compat","fixture-missing"]}}
            }))).unwrap();
            fs::write(dir.join(PROFILE_PATCH_FILENAME),
                "- insert:\n  - id: row\n    name: fixture-compat\n- id: absent\n  disabled: true\n").unwrap();
            let permission_file = dir.join(crate::profile_contracts::EXEMPTIONS_FILE);
            let write_policy = |granted, invalid_key| {
                let mut permissions = Map::new();
                permissions.insert(String::from(invalid_key), json!([]));
                if granted {
                    permissions.insert("fixture-compat@1.0.0".into(), json!([version]));
                }
                fs::write(&permission_file, json_file(&Value::Object(permissions))).unwrap();
            };
            write_policy(initial_grant, "obsolete-key");
            let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
            let mut lines = Vec::new();
            let profile = prepared.start_with_report(&mut |line| {
                lines.push(line.to_owned());
                if line.starts_with("patch: entry") {
                    write_policy(!initial_grant, "updated-key");
                }
            }).unwrap();
            assert_eq!(profile.layers.iter().any(|b| b.package == "fixture-compat"), initial_grant);
            assert_eq!(profile.tree().unwrap().has_service("fixture-compat").unwrap(), !initial_grant);
            assert!(lines.iter().all(|line| !line.contains("obsolete-key")));
            let order = lines.iter().position(|line| line.starts_with("patch: entry")).unwrap();
            assert!(lines[order + 1].contains("updated-key"));
            assert_eq!(lines.iter().filter(|line| line.contains("updated-key")).count(), 1);
            assert_eq!(lines.iter().any(|line| line.contains("disabling profile plugin row")), initial_grant);
        }
    }

    #[test]
    fn root_include_assigns_ids_after_overlays_before_native_admission() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"), "{}").unwrap();
        let profile_patch = "- insert:\n  - id: anonymous-group\n    name: cordis:group\n    group: true\n    config: []\n";
        let home_patch = "- id: anonymous-group\n  insert:\n  - id: false\n    name: fixture-good\n  - name: fixture-rejected\n    inject: false\n";
        fs::write(dir.join(PROFILE_PATCH_FILENAME), profile_patch).unwrap();
        fs::write(home.path().join(PROFILE_PATCH_FILENAME), home_patch).unwrap();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        let profile = prepared.start_with_report(&mut |_| {}).unwrap();
        let children = profile.tree().unwrap().rows()[0]["config"].as_array().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0]["name"], "fixture-good");
        assert!(children[0]["id"].is_string());
        let warning = profile.warnings.iter().find(|w| w.contains("fixture-rejected")).unwrap();
        assert!(!warning.contains("(no id)"));
        assert_eq!(fs::read_to_string(dir.join(PROFILE_PATCH_FILENAME)).unwrap(), profile_patch);
        assert_eq!(fs::read_to_string(home.path().join(PROFILE_PATCH_FILENAME)).unwrap(), home_patch);
    }

    #[test]
    fn admitted_host_reads_root_file_after_preflight_and_before_entry_audit() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"), "{}").unwrap();
        fs::write(
            dir.join(PROFILE_PATCH_FILENAME),
            "- insert:\n  - id: patch-row\n    name: patch-fixture\n- id: missing\n  disabled: true\n",
        )
        .unwrap();
        let root = dir.join(PROFILE_ROOT_FILENAME);
        let start = |replacement| {
            PreparedDesktopProfile::prepare(home.path()).unwrap().start_with_report(&mut |line| {
                if line.starts_with("patch: entry") {
                    fs::write(&root, replacement).unwrap();
                }
            })
        };
        let profile = start("- name: file-fixture\n").unwrap();
        let rows = profile.tree().unwrap().rows();
        assert_eq!(rows[0]["name"], "file-fixture");
        assert!(rows[0]["id"].is_string());
        assert_eq!(rows[1]["id"], "patch-row");
        assert_eq!(fs::read_to_string(&root).unwrap(), "- name: file-fixture\n");

        let result = start("- name: cordis:group\n  group: true\n  config: [false]\n");
        let error = result.err().expect("the root Include must activate");
        let message = error.message_string();
        assert!(message.contains("include (required)\n    Package: cordis:include"));
        assert!(message.contains("ConfigFileError: failed to validate config file"));
        assert!(message.contains("entry must be an object"));
    }

    #[test]
    fn admitted_host_reads_the_current_profile_manifest_and_only_then_normalizes_it() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("package.json");
        fs::write(&file, "null").unwrap();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        let retired = official_bundles().retired_bundles.iter().next().unwrap();
        let selected = json!({"dsh":{"profile":{"bundles":[retired, "fixture-missing-bundle"]}}, "private":true});
        fs::write(&file, json_file(&selected)).unwrap();
        let profile = prepared.start_with_report(&mut |_| {}).unwrap();
        assert_eq!(profile.skipped.len(), 1);
        assert_eq!(profile.skipped[0].0, "fixture-missing-bundle");
        let saved: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved, json!({"dsh":{"profile":{"bundles":["fixture-missing-bundle"]}}, "private":true}));

        fs::write(&file, json_file(&selected)).unwrap();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        assert_eq!(fs::read(&file).unwrap(), json_file(&selected));
        fs::remove_file(&file).unwrap();
        let error = prepared.start_for_host().err().expect("removed manifest");
        assert!(error.message_string().contains("failed to read profile manifest"));
        assert!(!file.exists());
    }

    #[test]
    fn skipped_bundles_are_written_once_before_a_later_host_failure() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"),r#"{"name":"fixture","dsh":{"profile":{"bundles":["first-missing","second-missing"]}}}"#).unwrap();
        fs::write(home.path().join(PROFILE_PATCH_FILENAME),"invalid-home-patch: true").unwrap();
        let mut writes = Vec::new();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        let error = prepared.start_with_report(&mut |line| writes.push(line.to_owned())).err().expect("bad home patch");
        assert!(error.to_string().contains("top-level YAML array"));
        assert_eq!(writes.len(), 2);
        for (line, name) in writes.iter().zip(["first-missing", "second-missing"]) {
            assert!(line.starts_with(&format!("dsh: skipping profile bundle \"{name}\": ")));
            assert!(line.ends_with('\n'));
        }
        fs::write(dir.join(PROFILE_PATCH_FILENAME),"invalid-profile-patch: true").unwrap();
        let mut before_load = Vec::new();
        let prepared = PreparedDesktopProfile::prepare(home.path()).unwrap();
        assert!(prepared.start_with_report(&mut |line| before_load.push(line.to_owned())).is_err());
        assert!(before_load.is_empty());
    }

    #[test]
    fn native_host_startup_applies_loader_entry_admission() {
        let home = tempfile::tempdir().unwrap();
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"),r#"{"name":"test-profile","dsh":{"profile":{"bundles":[]}}}"#).unwrap();
        let patch = dir.join(PROFILE_PATCH_FILENAME);
        fs::write(&patch,"- insert:\n  - id: optional-test\n    name: test-package\n    inject: false\n  - id: sibling\n    name: surviving-package\n").unwrap();
        let profile=PreparedDesktopProfile::prepare(home.path()).unwrap().start_for_host().unwrap();
        assert!(profile.warnings.iter().any(|line|line.contains("optional-test (test-package): invalid entry options")));
        assert!(!profile.tree().unwrap().has_service("test-package").unwrap());
        assert!(profile.tree().unwrap().has_service("surviving-package").unwrap());
        fs::write(&patch,"- insert:\n  - id: modules\n    name: test-package\n    group: true\n    config: false\n").unwrap();
        let error=PreparedDesktopProfile::prepare(home.path()).unwrap().start_for_host().err().expect("required invalid entry");
        assert!(error.to_string().contains("modules (required)"));
        let rendered=crate::desktop_backend::BackendFailure::host_fatal(error).host_diagnostic().unwrap();
        assert!(String::from_utf16_lossy(&rendered.0).contains(PROFILE_ROOT_FILENAME));
    }

    #[test]
    fn cache_domain_route_is_independent_of_workspace_storage() {
        use crate::projection_cache::{DomainStorage, DOMAIN};
        let tmp = tempfile::tempdir().unwrap();
        let mut profile = DesktopProfile::open(tmp.path()).unwrap();
        let storage_path = tmp.path().join("projections.sqlite");
        let patches: Vec<Patch> = serde_json::from_value(json!([{"insert":[
            {"id":"domain","name":"@deepseek-ai/dsh-storage-domain","config":{"backend":"json","routes":{"session_projcache":"sqlite"}}},
            {"id":"json","name":"@deepseek-ai/dsh-storage-json","config":{"root":tmp.path()}},
            {"id":"db","name":"@deepseek-ai/dsh-storage-sqlite","config":{"path":storage_path}}
        ]}])).unwrap();
        profile.composed = Tree::compose(patches.iter());
        assert!(matches!(profile.workspace_file(tmp.path()).unwrap(),
            crate::workspaces::WorkspaceFile::Json(p) if p == tmp.path().join("workspace.json")));
        assert!(matches!(
            profile.domain_storage(tmp.path(), DOMAIN).unwrap(),
            DomainStorage::MountedSqlite(_)
        ));
        assert!(storage_path.is_file());
    }

    #[test]
    fn language_bootstrap_uses_the_active_settings_namespace() {
        let tmp = tempfile::tempdir().unwrap();
        let mut profile = DesktopProfile::open(tmp.path()).unwrap();
        let rows = |locale: Value| json!([{"insert":[
            {"id":"settings","name":"@deepseek-ai/dsh-settings"},
            {"id":"unused","name":"@deepseek-ai/dsh-client-locale","config":{"preference":"de"}},
            {"id":"group","group":true,"config":[locale]}
        ]}]);
        let apply = |profile: &mut DesktopProfile, data| {
            let patches: Vec<Patch> = serde_json::from_value(data).unwrap();
            profile.composed = Tree::compose(patches.iter());
        };
        let mut locale = json!({"id":"locale","name":"@deepseek-ai/dsh-client-locale"});
        apply(&mut profile, rows(locale.clone()));
        assert_eq!(profile.locale_preference().unwrap(), None);
        locale["config"] = json!({"preference":"fr-CA"});
        apply(&mut profile, rows(locale.clone()));
        assert_eq!(profile.locale_preference().unwrap().as_deref(), Some("fr-CA"));
        locale["config"] = json!({"preference":null});
        apply(&mut profile, rows(locale.clone()));
        assert!(profile.locale_preference().is_err());
        locale["config"] = json!({"preference":"ja"});
        locale["disabled"] = json!(true);
        apply(&mut profile, rows(locale));
        assert!(profile.locale_preference().is_err());
    }

    #[test]
    fn explicit_locale_writes_the_profile_and_survives_a_new_owner() {
        let home = tempfile::tempdir().unwrap();
        let profile = DesktopProfile::open(home.path()).unwrap();
        let first = profile.mount_welcome(home.path()).unwrap();
        first.set_locale_preference("ja").unwrap();
        assert_eq!(first.locale_preference().unwrap().as_deref(), Some("ja"));
        let path = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile
            .join(PROFILE_PATCH_FILENAME);
        let persisted = fs::read(&path).unwrap();
        assert!(first.set_locale_preference("not a locale").is_err());
        assert_eq!(fs::read(&path).unwrap(), persisted);
        let reopened = DesktopProfile::open(home.path()).unwrap().mount_welcome(home.path()).unwrap();
        assert_eq!(reopened.locale_preference().unwrap().as_deref(), Some("ja"));
    }

    #[test]
    fn file_export_uses_only_the_composed_local_read_provider() {
        let home = tempfile::tempdir().unwrap();
        let mut profile = DesktopProfile::open(home.path()).unwrap();
        let file_plugin = |name: &str| json!({"name":name, "id":name});
        let cases = [
            ("@deepseek-ai/dsh-fs-local", None, true),
            ("@deepseek-ai/dsh-fs-sandbox", None, true),
            ("@deepseek-ai/dsh-fs-ssh", None, false),
            ("@deepseek-ai/dsh-fs-local", Some(file_plugin("@deepseek-ai/dsh-fs-ssh")), false),
            ("@deepseek-ai/dsh-fs-local", Some(file_plugin("custom-fs")), false),
            ("@deepseek-ai/dsh-fs-local", Some(json!({"id":"group","name":"cordis:group","group":true,"isolate":{"fs":true},"config":[]})), false),
            ("@deepseek-ai/dsh-fs-local", Some(json!({"id":"group","name":"cordis:group","group":true,"isolate":{"planMode":true},"config":[]})), true),
        ];
        for (provider, extra, expected) in cases {
            let mut rows = ["@deepseek-ai/dsh-api-workspace-files", "@deepseek-ai/dsh-session",
                "@deepseek-ai/dsh-typert-registry", "@deepseek-ai/dsh-session-projection",
                "@deepseek-ai/dsh-sandbox-policy", provider].map(file_plugin).to_vec();
            rows.extend(extra);
            profile.composed = Tree::with_entries(rows, None);
            let mounted = profile.file_drag_host(home.path(), home.path(), Err("no persistence".into())).is_ok();
            assert_eq!(mounted, expected, "{provider}");
        }
    }

    #[test]
    fn workspace_and_projection_share_one_memory_store_for_the_profile_lifetime() {
        use crate::projection_cache::{DomainStorage, DOMAIN};
        let tmp = tempfile::tempdir().unwrap();
        let mut profile = DesktopProfile::open(tmp.path()).unwrap();
        let patches:Vec<Patch> = serde_json::from_value(json!([{"insert":[
            {"id":"domain","name":"@deepseek-ai/dsh-storage-domain","config":{"backend":"sqlite"}},
            {"id":"db","name":"@deepseek-ai/dsh-storage-sqlite","config":{"path":":memory:","journalMode":"truncate"}}
        ]}])).unwrap();
        profile.composed = Tree::compose(patches.iter());
        let crate::workspaces::WorkspaceFile::MountedSqlite(workspace) =
            profile.workspace_file(tmp.path()).unwrap()
        else {
            panic!("expected SQLite workspace")
        };
        let DomainStorage::MountedSqlite(cache) =
            profile.domain_storage(tmp.path(), DOMAIN).unwrap()
        else {
            panic!("expected SQLite projection cache")
        };
        drop(profile);
        let raw = serde_json::value::RawValue::from_string(r#"{"rows":{}}"#.into()).unwrap();
        cache.put_record("sessions", "s", &raw).unwrap();
        workspace
            .workspace_transaction::<_, String>(|db| {
                let names: i64 = db
                    .query_row("SELECT count(*) FROM units", [], |r| r.get(0))
                    .map_err(|e| e.to_string())?;
                let data: String = db
                    .query_row(
                        "SELECT value FROM u_session_projcache_sessions WHERE key='s'",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(|e| e.to_string())?;
                assert_eq!((names, data.as_str()), (2, raw.get()));
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn repeated_boot_preserves_user_patch_and_orders_default_layers() {
        let tmp = tempfile::tempdir().unwrap();
        let profile = DesktopProfile::open(tmp.path()).unwrap();
        assert!(profile.skipped.is_empty(), "{:?}", profile.skipped);
        assert_eq!(
            profile
                .layers
                .iter()
                .map(|l| &l.package)
                .collect::<Vec<_>>(),
            official_bundles().profile_templates["web"]
                .bundles
                .iter()
                .collect::<Vec<_>>()
        );
        assert!(!profile.layers[0].patches.is_empty());
        assert!(profile.workspace_services().is_ok());
        let path = tmp.path().join("profiles/desktop/cordis.patch.yml");
        fs::write(&path, "- id: workspace\n  disabled: true\n").unwrap();
        assert_eq!(
            DesktopProfile::open(tmp.path()).unwrap().user[0]["disabled"],
            true
        );
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            "- id: workspace\n  disabled: true\n"
        );
    }
}

#[cfg(test)]
mod admission_tests {
    use super::*;

    fn local_bundle(dir: &Path, name: &str, range: &str) -> std::path::PathBuf {
        let pkg = dir.join("node_modules").join(name);
        fs::create_dir_all(&pkg).unwrap();
        let manifest = json!({"name":name,"version":"1.0.0+local","exports":{".":"./main.js"},"engines":{"dsh":range},"dsh":{"bundle":{"patch":["first.yml","second.yml"]}}});
        fs::write(pkg.join("package.json"), json_file(&manifest)).unwrap();
        fs::write(pkg.join("first.yml"), "- id: first\n").unwrap();
        fs::write(pkg.join("second.yml"), "- id: second\n").unwrap();
        pkg
    }

    #[test]
    fn external_bundle_is_checked_before_reading_patches_and_preserves_the_user_layer() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("profiles/desktop");
        fs::create_dir_all(&dir).unwrap();
        let package = "@acme/plugin";
        fs::write(
            dir.join("package.json"),
            json_file(&json!({"dsh":{"profile":{"bundles":[package]}}})),
        )
        .unwrap();
        let installed = local_bundle(dir.parent().unwrap(), package, ">=99");
        let removed = installed.join("second.yml");
        fs::remove_file(&removed).unwrap();
        let denied = DesktopProfile::open(tmp.path()).unwrap();
        assert!(denied.skipped[0]
            .1
            .contains("Exact-version exemption: not active"));
        let version = profile_compatibility::runtime_version().unwrap();
        let key = format!("{package}@1.0.0+local");
        fs::write(
            dir.join("compatibility.json"),
            json_file(&json!({(key):[version],"bad@*":[version]})),
        )
        .unwrap();
        let missing = DesktopProfile::open(tmp.path()).unwrap();
        assert!(missing.skipped[0].1.contains("second.yml"));
        assert_eq!(missing.warnings.len(), 1);
        fs::write(removed, "- id: second\n").unwrap();
        let active = DesktopProfile::open(tmp.path()).unwrap();
        assert!(active.skipped.is_empty());
        assert_eq!(
            active.layers[0]
                .patches
                .iter()
                .map(|r| r["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["first", "second"]
        );
        fs::write(dir.join("cordis.patch.yml"), "not an array").unwrap();
        assert!(DesktopProfile::open(tmp.path()).is_err());
    }

    #[test]
    fn embedded_installation_precedes_local_shadow_and_conflicts_disable_nested_rows() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("profiles/desktop");
        let shadow = &official_bundles().profile_templates["web"].bundles[0];
        local_bundle(&dir, shadow, ">=99");
        let name = "@acme/p";
        local_bundle(&dir, name, ">=99");
        fs::write(dir.join("cordis.patch.yml"),format!("- insert:\n  - name: cordis:group\n    group: true\n    config:\n      - name: {name:?}\n        id: test\n      - name: {name:?}\n        disabled: true\n      - name: unresolved-name\n")).unwrap();
        let profile = DesktopProfile::open(tmp.path()).unwrap();
        assert!(profile.layers.iter().any(|l| &l.package == shadow));
        assert_eq!(profile.warnings.len(), 1);
        assert!(profile.warnings[0].contains("row \"test\""));
        assert!(!profile.tree().unwrap().has_service(name).unwrap());
        assert!(profile
            .tree()
            .unwrap()
            .has_service("unresolved-name")
            .unwrap());
    }
}
