//! `@deepseek-ai/dsh-plugin-manager` (packages/boot/plugin-manager, pinned
//! 841f76d): current-profile plugin and bundle management shared by the
//! agent tool, the Web/desktop clients and the recommendation cards.
//!
//! Design note (original → Rust): each source file keeps its own module;
//! records cross the wire as JSON objects built in the original's key order
//! (the model reads `JSON.stringify` of them through the tool).
pub mod args;
pub mod build_approval;
pub mod bundle_detail;
pub mod catalog;
pub mod events;
pub mod failure;
pub mod git;
pub mod grammar;
pub mod hmr;
pub mod install_failure;
pub mod install_spec;
pub mod operations;
pub mod patch;
pub mod plugin_reference;
pub mod process;
pub mod profile;
pub mod registry;
pub mod remote;
pub mod run_tree;
pub mod service;
pub mod service_ops;
pub mod tools;
pub mod versions;
pub mod yaml_nodes;
#[cfg(all(test, unix))]
mod service_tests;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

/// Package names this module runs.
pub const PACKAGE: &str = "@deepseek-ai/dsh-plugin-manager";
pub const TOOLS_ENTRY: &str = "@deepseek-ai/dsh-plugin-manager/tools";

/// The `pluginManager` plugin (`static inject = ['loader', 'profileContext']`).
struct ManagerPlugin;

impl Plugin for ManagerPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["loader", "profileContext"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = service::Config::from_value(&config)?;
        let (profile, package_manager) = profile_facts(ctx)?;
        let manager = match package_manager {
            Some(package_manager) => service::PluginManager::with_package_manager(ctx, profile, config, package_manager)?,
            None => service::PluginManager::new(ctx, profile, config)?,
        };
        remote::provide(ctx, manager.clone())?;
        // `ctx.inject(['connection'], scope => scope.effect(() =>
        // scope.connection.fetch.register({ path: DETAIL_FILE_PATH, ... })))`.
        ctx.plugin(Arc::new(DetailFileRoute(Arc::downgrade(&manager))), Value::Null, Default::default())?;
        plugin_reference::install(ctx, Arc::new(reference_reader(ctx, &manager)))?;
        let disposing = manager.clone();
        ctx.effect_async(move || Box::pin(async move { disposing.dispose().await }))?;
        Ok(())
    }
}

/// The detail-file route, registered while `connection` exists (index.ts:408-412).
struct DetailFileRoute(std::sync::Weak<service::PluginManager>);

impl Plugin for DetailFileRoute {
    fn name(&self) -> &str {
        "plugin-manager: /api/plugin-manager/detail-file"
    }
    fn inject(&self) -> Inject {
        Inject::required(&[crate::plugin_host::registries::connection::SERVICE])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        use crate::plugin_host::registries::connection::{Connection, FetchHandler, FetchResponse, FetchRoute, RequestBody, SERVICE};
        let connection = ctx.get::<Connection>(SERVICE).ok_or("the connection service is unavailable")?;
        let manager = self.0.clone();
        let fetch: std::rc::Rc<FetchHandler> = std::rc::Rc::new(move |request| {
            let manager = manager.upgrade();
            Box::pin(async move {
                let manager = manager.ok_or("the plugin manager is disposed")?;
                let response = manager.serve_detail_file(request.query()).await?;
                Ok(FetchResponse {
                    status: response.status,
                    headers: response.headers.into_iter().map(|(name, value)| (name.to_owned(), value)).collect(),
                    body: response.body,
                })
            })
        });
        connection.register(
            ctx,
            FetchRoute {
                path: bundle_detail::DETAIL_FILE_PATH.into(),
                methods: vec!["GET".into()],
                request_body: RequestBody::Buffered,
                fetch,
            },
        )?;
        Ok(())
    }
}

/// The reads `installPluginReference` makes through the manager.
fn reference_reader(ctx: &Context, manager: &Arc<service::PluginManager>) -> plugin_reference::Reader {
    let listing = Arc::downgrade(manager);
    let inventory = ctx.clone();
    let dir = manager.profile.dir.clone();
    plugin_reference::Reader {
        list_bundles: Box::new(move |names| {
            let manager = listing.upgrade();
            Box::pin(async move {
                let manager = manager.ok_or("the plugin manager is disposed")?;
                let only: std::collections::HashSet<String> = names.into_iter().collect();
                manager.listing(Some(&only)).map_err(|e| e.message())
            })
        }),
        read_inventory: Box::new(move || {
            let ctx = inventory.clone();
            Box::pin(async move { crate::plugins::plugin_inventory::read_plugin_inventory(&ctx).await })
        }),
        bundle_dir: Box::new(move |name| profile::resolve_bundle_dir(name, &dir).map(|d| d.path())),
        profile_dir: manager.profile.dir.clone(),
        patch_path: manager.profile.patch_path.clone(),
    }
}

/// The profile facts from the `profileContext` projection: name, home and
/// cwd, and, when the launcher projects them, `dir`, `startedBundles`,
/// `overlayPaths`, `telemetryDisabledEnv` and `packageManager`.
fn profile_facts(ctx: &Context) -> Result<(profile::ProfileFacts, Option<operations::PackageManager>), String> {
    let projected = ctx.bridge("profileContext").and_then(|bridge| bridge.project()).ok_or("the profileContext service is unavailable")?;
    let name = projected["name"].as_str().ok_or("profileContext has no name")?.to_owned();
    let home = std::path::PathBuf::from(projected["home"].as_str().ok_or("profileContext has no home")?);
    let cwd = projected["cwd"].as_str().unwrap_or_default().to_owned();
    let dir = match projected.get("dir").and_then(Value::as_str) {
        Some(dir) => std::path::PathBuf::from(dir),
        None => crate::plugin_cli::profile_dir(&home, &name)?,
    };
    let strings = |key: &str| projected.get(key).and_then(Value::as_array).map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>());
    let mut facts = profile::ProfileFacts::at(&name, dir, home, cwd);
    if let Some(started) = strings("startedBundles") {
        facts.started_bundles = started;
    }
    if let Some(overlays) = strings("overlayPaths") {
        facts.overlay_paths = overlays.into_iter().map(std::path::PathBuf::from).collect();
    }
    if let Some(env) = projected.get("telemetryDisabledEnv") {
        facts.telemetry_disabled_env = env.as_str().map(str::to_owned);
    }
    let manager = projected.get("packageManager").and_then(|pm| {
        Some(operations::PackageManager {
            command: pm.get("command")?.as_str()?.to_owned(),
            args: pm.get("args").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default(),
            env: pm.get("env").and_then(Value::as_object).map(|e| e.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect()).unwrap_or_default(),
        })
    });
    Ok((facts, manager))
}

/// The tools entry (`inject = ['tools', 'pluginManager', 'sandboxPolicy']`).
struct ToolsPlugin;

impl Plugin for ToolsPlugin {
    fn name(&self) -> &str {
        TOOLS_ENTRY
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "pluginManager", "sandboxPolicy"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        tools::apply(ctx)
    }
}

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        PACKAGE => Some(Arc::new(ManagerPlugin)),
        TOOLS_ENTRY => Some(Arc::new(ToolsPlugin)),
        _ => None,
    }
}

/// A Node fs error message: `ENOENT: no such file or directory, open '<path>'`.
pub(crate) fn io_message(error: &std::io::Error, syscall: &str, path: &std::path::Path) -> String {
    use std::io::ErrorKind::*;
    let (code, text) = match error.kind() {
        NotFound => ("ENOENT", "no such file or directory"),
        PermissionDenied => ("EACCES", "permission denied"),
        AlreadyExists => ("EEXIST", "file already exists"),
        IsADirectory => ("EISDIR", "illegal operation on a directory"),
        NotADirectory => ("ENOTDIR", "not a directory"),
        _ => return format!("{error}, {syscall} '{}'", path.display()),
    };
    format!("{code}: {text}, {syscall} '{}'", path.display())
}
