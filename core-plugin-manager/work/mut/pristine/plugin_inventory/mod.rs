//! `@deepseek-ai/dsh-host-plugin-inventory` (packages/host/plugin-inventory,
//! pinned 841f76d): a read-only projection of the Loader's plugin entries,
//! the `pluginInventory/list` Remote, and `readPluginInventory(ctx)` that the
//! plugin manager reads.
//!
//! The entries come from the profile's `LiveLoader` (service
//! [`LIVE_LOADER`], spine ask 53), which records every row including
//! disabled ones; a [`LoaderEntries`] source under [`LOADER_ENTRIES`]
//! takes precedence (tests, other hosts).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{Context, ServiceBridge};
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// Service name of the Loader's entry view.
pub const LOADER_ENTRIES: &str = "loaderEntries";

/// One Loader entry (`Entry` of cordis-plugin-loader), as the inventory and
/// the plugin manager read it.
#[derive(Clone, Debug, PartialEq)]
pub struct LoaderEntry {
    /// The Loader-tree entry id (`entry.id`, e.g. `include:plugin-manager`).
    pub id: String,
    /// The row's own options: `id`, `name`, `group`, `disabled`, `config`.
    pub options: Value,
    /// Effective enablement, including disabled ancestor groups (`!entry.disabled`).
    pub enabled: bool,
    /// The entry's root fiber, when it has one.
    pub fiber: Option<EntryFiber>,
    /// `entry.parent.tree.ctx.baseUrl`.
    pub base_url: Option<String>,
    /// `entry.parent.tree.ctx.fiber.entry?.id`: the entry id of the tree
    /// that carries this entry (`include` for the profile's include tree).
    pub tree_entry_id: Option<String>,
}

/// One entry fiber's state.
#[derive(Clone, Debug, PartialEq)]
pub struct EntryFiber {
    pub uid: Option<u64>,
    /// `pending`, `loading`, `active`, `failed`, `unloading`, or `None` for disposed.
    pub phase: Option<&'static str>,
    /// The failure message of a failed fiber.
    pub error: Option<String>,
}

/// The Loader's current entries (`ctx.loader.entries()`).
pub trait LoaderEntries: Send + Sync {
    fn entries(&self) -> Vec<LoaderEntry>;
}

/// The service value provided under [`LOADER_ENTRIES`].
pub struct LoaderEntriesService(pub Arc<dyn LoaderEntries>);

/// Service name of the live profile Loader (`plugin_host::loader::LiveLoader`).
pub const LIVE_LOADER: &str = "liveLoader";

/// One `LiveLoader` entry as the inventory reads it. A fiber that reached
/// `disposed` has no `uid` (`fiber.uid === null`).
fn from_mounted(entry: crate::plugin_host::loader::MountedEntry) -> LoaderEntry {
    let phase = entry.phase();
    let fiber = entry.fiber.as_ref().map(|fiber| EntryFiber {
        uid: (fiber.state() != crate::plugin_host::FiberState::Disposed).then_some(fiber.id),
        phase,
        error: (phase == Some("failed")).then(|| fiber.error()).flatten(),
    });
    LoaderEntry {
        id: entry.id,
        options: entry.options,
        enabled: entry.enabled,
        fiber,
        base_url: entry.base_url,
        tree_entry_id: entry.tree_entry_id,
    }
}

/// The current entries (`ctx.loader.entries()`): an explicit
/// [`LoaderEntriesService`], else the profile's `LiveLoader`, else none.
/// Read on every call, so entries mounted after this plugin are seen.
pub fn loader_entries(ctx: &Context) -> Vec<LoaderEntry> {
    if let Some(service) = ctx.get::<LoaderEntriesService>(LOADER_ENTRIES) {
        return service.0.entries();
    }
    ctx.get::<crate::plugin_host::loader::LiveLoader>(LIVE_LOADER)
        .map(|loader| loader.entries().into_iter().map(from_mounted).collect())
        .unwrap_or_default()
}

/// Package display metadata for a module at a base URL (`pluginPackages.metaOf`);
/// none without the `pluginPackages` resolution, as in the original.
fn meta_of(ctx: &Context, name: &str, base_url: &str) -> Option<Value> {
    if !ctx.has("pluginPackages") {
        return None;
    }
    let path = url::Url::parse(base_url).ok()?.to_file_path().ok()?;
    crate::package_resources::profile_plugin_meta(name, path.parent()?)
}

/// The agent-preset roster's per-preset compositions
/// (`agentPresets.compositionInventory()`), each `{ id, name?, isDefault,
/// broken?, rows: [{ entryId, moduleName, enabled, condition?, fiberState? }] }`
/// with `fiberState` the numeric Cordis `FiberState`.
pub trait CompositionInventory: Send + Sync {
    fn composition_inventory(&self) -> crate::plugin_host::BoxFuture<'static, Result<Vec<Value>, String>>;
}

/// The value the agent-preset roster provides under `agentPresets` for the inventory.
pub struct AgentPresetsInventory(pub Arc<dyn CompositionInventory>);

/// `FIBER_PHASE[state]`.
fn fiber_phase(state: Option<&Value>) -> Value {
    match state.and_then(Value::as_u64) {
        Some(0) => json!("pending"),
        Some(1) => json!("loading"),
        Some(2) => json!("active"),
        Some(3) => json!("failed"),
        Some(5) => json!("unloading"),
        _ => Value::Null,
    }
}

/// `readPluginInventory(ctx)`: `{ entries, agentPresets?, managementAvailable? }`.
pub async fn read_plugin_inventory(ctx: &Context) -> Result<Value, String> {
    let snapshot = read_entries(ctx);
    let Some(presets) = ctx.get::<AgentPresetsInventory>("agentPresets") else { return Ok(snapshot) };
    let groups = presets.0.composition_inventory().await?;
    let base = ctx.base_url().map(str::to_owned);
    let groups: Vec<Value> = groups
        .into_iter()
        .map(|mut group| {
            if let Some(rows) = group.get_mut("rows").and_then(Value::as_array_mut) {
                for row in rows.iter_mut() {
                    let Some(object) = row.as_object_mut() else { continue };
                    let state = object.shift_remove("fiberState");
                    object.insert("fiberPhase".into(), fiber_phase(state.as_ref()));
                    let name = object.get("moduleName").and_then(Value::as_str).unwrap_or_default().to_owned();
                    if let Some(meta) = base.as_deref().and_then(|base| meta_of(ctx, &name, base)) {
                        object.insert("meta".into(), meta);
                    }
                }
            }
            group
        })
        .collect();
    let mut out = Map::new();
    out.insert("entries".into(), snapshot["entries"].clone());
    out.insert("agentPresets".into(), Value::Array(groups));
    if let Some(available) = snapshot.get("managementAvailable") {
        out.insert("managementAvailable".into(), available.clone());
    }
    Ok(Value::Object(out))
}

/// The Loader entries part of the snapshot (no preset roster).
pub fn read_entries(ctx: &Context) -> Value {
    let mut entries = Vec::new();
    for entry in loader_entries(ctx) {
        if crate::profile_tree::truthy(entry.options.get("group")) {
            continue;
        }
        let mut out = Map::new();
        out.insert("entryId".into(), json!(entry.id));
        out.insert("moduleName".into(), entry.options.get("name").cloned().unwrap_or(Value::Null));
        out.insert("enabled".into(), json!(entry.enabled));
        let phase = entry.fiber.as_ref().and_then(|fiber| fiber.phase);
        out.insert("fiberPhase".into(), json!(phase));
        if phase == Some("failed") {
            if let Some(error) = entry.fiber.as_ref().and_then(|fiber| fiber.error.clone()) {
                out.insert("diagnostic".into(), json!(error));
            }
        }
        let name = entry.options.get("name").and_then(Value::as_str).unwrap_or_default();
        if let Some(meta) = entry.base_url.as_deref().and_then(|base| meta_of(ctx, name, base)) {
            out.insert("meta".into(), meta);
        }
        entries.push(Value::Object(out));
    }
    let mut snapshot = Map::new();
    snapshot.insert("entries".into(), Value::Array(entries));
    if ctx.has("pluginManager") {
        snapshot.insert("managementAvailable".into(), json!(true));
    }
    Value::Object(snapshot)
}

/// `PluginInventoryGateway`: the `pluginInventory` Remote service.
pub struct PluginInventoryGateway {
    ctx: Context,
}

impl PluginInventoryGateway {
    /// `@Remote('list')`.
    pub async fn list(&self) -> Result<Value, String> {
        read_plugin_inventory(&self.ctx).await
    }
}

struct Bridge(Arc<PluginInventoryGateway>);
impl ServiceBridge for Bridge {
    fn call(
        &self,
        _caller: Context,
        method: String,
        _args: Vec<Value>,
    ) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let gateway = self.0.clone();
        Box::pin(async move {
            match method.as_str() {
                "list" => gateway.list().await,
                other => Err(format!("{other}() is not available to JavaScript plugins")),
            }
        })
    }
}

struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-host-plugin-inventory"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["loader"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let gateway = Arc::new(PluginInventoryGateway { ctx: ctx.clone() });
        ctx.provide("pluginInventory", gateway.clone(), Some(Arc::new(Bridge(gateway))))?;
        Ok(())
    }
}

pub fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-host-plugin-inventory").then(|| Arc::new(InventoryPlugin) as Arc<dyn Plugin>)
}

#[cfg(test)]
mod tests;
