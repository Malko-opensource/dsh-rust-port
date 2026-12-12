//! The `pluginManager` service value and its Remote surface (`@Remote`
//! methods of `PluginManager`), callable by JavaScript plugins and the
//! gateway through the service bridge with typert positional arguments.
use super::service::PluginManager;
use super::service_ops::{InstallOptions, UpdateOptions};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use serde_json::Value;
use std::sync::Arc;

/// The value provided as `ctx.pluginManager`.
pub struct ManagerService(pub Arc<PluginManager>);

/// `Registry | undefined` of an options object: absent, `null`, or a URL.
fn registry_option(options: &Value) -> Option<Option<String>> {
    match options.get("registry") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(value) => Some(value.as_str().map(str::to_owned)),
    }
}

fn strings(value: Option<&Value>) -> Option<Vec<String>> {
    value.and_then(Value::as_array).map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
}

/// Call one Remote method by name with its positional arguments.
pub async fn call(manager: Arc<PluginManager>, method: &str, args: Vec<Value>) -> Result<Value, String> {
    let arg = |index: usize| args.get(index).cloned().unwrap_or(Value::Null);
    let text = |index: usize| -> Result<String, String> { arg(index).as_str().map(str::to_owned).ok_or_else(|| format!("{method}: argument {index} must be a string")) };
    let flag = |index: usize| -> Result<bool, String> { arg(index).as_bool().ok_or_else(|| format!("{method}: argument {index} must be a boolean")) };
    let failure = |error: super::failure::Failure| error.message();
    Ok(match method {
        "listPlugins" => Value::Array(manager.list_plugins().await.map_err(failure)?),
        "listBundles" => Value::Array(manager.list_bundles().map_err(failure)?),
        "listVersionExemptions" => manager.list_version_exemptions(),
        "registries" => manager.registries().await.to_json(),
        "setVersionExemption" => Value::Object(
            manager.set_version_exemption(&text(0)?, &text(1)?, flag(2)?, arg(3).as_bool() == Some(true)).await.map_err(failure)?,
        ),
        "inspect" => manager.inspect(&text(0)?, registry_option(&arg(1)), None).await.map_err(failure)?,
        "listVersions" => manager.list_versions(&text(0)?, registry_option(&arg(1)), None).await.map_err(failure)?,
        "updateBundle" => {
            let options = arg(2);
            manager
                .update_bundle(
                    &text(0)?,
                    &text(1)?,
                    UpdateOptions {
                        registry: registry_option(&options),
                        spec: options.get("spec").and_then(Value::as_str).map(str::to_owned),
                        request_id: options.get("requestId").and_then(Value::as_str).map(str::to_owned),
                        approved_builds: strings(options.get("approvedBuilds")),
                    },
                )
                .await
                .map_err(failure)?
        }
        "setPluginEnabled" => Value::Object(manager.set_plugin_enabled(&text(0)?, flag(1)?).await.map_err(failure)?),
        "setBundleEnabled" => Value::Object(manager.set_bundle_enabled(&text(0)?, flag(1)?).await.map_err(failure)?),
        "installBundle" => {
            let options = arg(1);
            let expected = options.get("expected").and_then(|e| Some((e.get("name")?.as_str()?.to_owned(), e.get("version")?.as_str()?.to_owned())));
            Value::Object(
                manager
                    .install_bundle(
                        &text(0)?,
                        InstallOptions {
                            enabled: options.get("enabled").and_then(Value::as_bool),
                            save_exact: options.get("saveExact").and_then(Value::as_bool) == Some(true),
                            request_id: options.get("requestId").and_then(Value::as_str).map(str::to_owned),
                            approved_builds: strings(options.get("approvedBuilds")),
                            registry: registry_option(&options),
                            expected,
                        },
                    )
                    .await
                    .map_err(failure)?,
            )
        }
        "waitForInstall" => manager.wait_for_install(&text(0)?).await?.map_or(Value::Null, Value::Object),
        "cancelInstall" => manager.cancel_install(&text(0)?).await,
        "removeBundle" => Value::Object(manager.remove_bundle(&text(0)?).await.map_err(failure)?),
        "readBundleDetail" => {
            let sources = strings(arg(2).get("npmFileSources")).unwrap_or_default();
            manager
                .read_bundle_detail(&text(0)?, &text(1)?, &sources)
                .await
                .map_err(|error| serde_json::to_string(&error).unwrap_or(error.message))?
        }
        other => return Err(format!("{other}() is not available to JavaScript plugins")),
    })
}

struct Bridge(std::sync::Weak<PluginManager>);

impl ServiceBridge for Bridge {
    fn call(&self, _caller: Context, method: String, args: Vec<Value>) -> BoxFuture<'static, Result<Value, String>> {
        let manager = self.0.upgrade();
        Box::pin(async move {
            let manager = manager.ok_or("the plugin manager is disposed")?;
            call(manager, &method, args).await
        })
    }
}

/// `ctx.provide('pluginManager', ...)`.
pub fn provide(ctx: &Context, manager: Arc<PluginManager>) -> Result<(), String> {
    let bridge = Arc::new(Bridge(Arc::downgrade(&manager)));
    ctx.provide("pluginManager", Arc::new(ManagerService(manager)), Some(bridge))?;
    Ok(())
}

/// The Remote methods, for the gateway's route table.
pub const METHODS: [&str; 15] = [
    "listPlugins", "listBundles", "listVersionExemptions", "registries", "setVersionExemption", "inspect", "listVersions",
    "updateBundle", "setPluginEnabled", "setBundleEnabled", "installBundle", "waitForInstall", "cancelInstall", "removeBundle",
    "readBundleDetail",
];
