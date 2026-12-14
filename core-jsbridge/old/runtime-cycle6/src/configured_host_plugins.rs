// Generated configured Host entry points. Included by plugin_config.rs.
pub struct ConfiguredHost {
    pub source: &'static str,
    apply: fn(&Value),
}
impl ConfiguredHost {
    pub fn activate(&self, raw: Option<&Value>) -> Result<Option<Value>, String> {
        if raw.is_some_and(contains_expression) { return Ok(None); }
        let config = lookup_synced(self.source, "Config").expect("compiled Host schema");
        let mut effective = config.resolve(raw, "$")?;
        if let Some(value) = &mut effective {
            normalize_json_numbers(value);
            (self.apply)(value);
        }
        Ok(effective)
    }
}
pub fn configured_host(id: &str) -> Option<ConfiguredHost> {
    match id {
        "@deepseek-ai/dsh-client-shortcuts" => Some(ConfiguredHost { source: "packages/client/shortcuts/src/index.ts", apply: host_536bff056ea8e806::apply }),
        "@deepseek-ai/dsh-client-ui-account-notifications" => Some(ConfiguredHost { source: "packages/client/ui-account-notifications/src/index.ts", apply: host_d44f475373e8fc28::apply }),
        "@deepseek-ai/dsh-client-ui-context-menu" => Some(ConfiguredHost { source: "packages/client/ui-context-menu/src/index.ts", apply: host_5161d66a9bd058c7::apply }),
        "@deepseek-ai/dsh-client-ui-settings-models" => Some(ConfiguredHost { source: "packages/client/ui-settings-models/src/index.ts", apply: host_7ed142770f17bf90::apply }),
        "@deepseek-ai/dsh-client-ui-workspace" => Some(ConfiguredHost { source: "packages/client/ui-workspace/src/index.ts", apply: host_04ea3cadedb9aa72::apply }),
        _ => None,
    }
}
#[doc = "packages/client/shortcuts/src/index.ts#apply"]
mod host_536bff056ea8e806 {
    pub(super) fn apply(_config: &serde_json::Value) {}
}
#[doc = "packages/client/ui-account-notifications/src/index.ts#apply"]
mod host_d44f475373e8fc28 {
    pub(super) fn apply(_config: &serde_json::Value) {}
}
#[doc = "packages/client/ui-context-menu/src/index.ts#apply"]
mod host_5161d66a9bd058c7 {
    pub(super) fn apply(_config: &serde_json::Value) {}
}
#[doc = "packages/client/ui-settings-models/src/index.ts#apply"]
mod host_7ed142770f17bf90 {
    pub(super) fn apply(_config: &serde_json::Value) {}
}
#[doc = "packages/client/ui-workspace/src/index.ts#apply"]
mod host_04ea3cadedb9aa72 {
    pub(super) fn apply(_config: &serde_json::Value) {}
}
/// Publish the selected Host’s volatile configuration for the packaged boot graph.
pub(crate) fn boot_synced(id: &str, path: &str, raw: Option<&Value>) -> Result<Option<Value>, String> {
    if let Some(host) = configured_host(id).filter(|host| host.source == path) {
        let Some(effective) = host.activate(raw)? else { return Ok(None) };
        let schema = lookup_synced(path, "Config").expect("compiled Host schema");
        return publish_resolved(schema, Some(&effective));
    }
    desktop_synced(path, raw)
}
