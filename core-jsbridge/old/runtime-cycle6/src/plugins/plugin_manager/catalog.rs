//! catalog.ts (`bundleCatalogEntry`) and the `@deepseek-ai/dsh-official-bundles`
//! lists the manager reads: `OPTIONAL_BUNDLES`, `PROTECTED_PLUGINS`,
//! `OFFICIAL_ON_DEMAND_CATALOG` and `OFFICIAL_CONNECTOR_CATALOG` (the
//! generated catalog module, read through `data_values`).
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

/// `PROTECTED_PLUGINS` (packages/util/official-bundles/src/plugin-manager.ts).
pub const PROTECTED_PLUGINS: [&str; 16] = [
    "@deepseek-ai/dsh-plugin-manager",
    "@deepseek-ai/cordis-plugin-loader",
    "@deepseek-ai/cordis-plugin-include",
    "@deepseek-ai/dsh-api-gateway",
    "@deepseek-ai/dsh-host-webserver",
    "@deepseek-ai/dsh-client-modules",
    "@deepseek-ai/dsh-client-ui-plugin-manager",
    "@deepseek-ai/dsh-host-plugin-inventory",
    "@deepseek-ai/dsh-typert-registry",
    "@deepseek-ai/dsh-api-remotes",
    "@deepseek-ai/dsh-api-remote-access",
    "@deepseek-ai/cordis-plugin-timer",
    "@deepseek-ai/dsh-client-connection",
    "@deepseek-ai/dsh-host-frontend-static",
    "@deepseek-ai/dsh-tools",
    "@deepseek-ai/dsh-hmr",
];

pub fn is_protected(name: &str) -> bool {
    PROTECTED_PLUGINS.contains(&name)
}

/// `OPTIONAL_BUNDLES`.
pub fn optional_bundles() -> &'static [String] {
    &crate::package_resources::official_bundles().optional_bundles
}

fn to_json(value: &crate::data_values::Value) -> Value {
    use crate::data_values::Value as D;
    match value {
        D::Null => Value::Null,
        D::Bool(b) => Value::Bool(*b),
        D::Number(n) => json!(n),
        D::Text(units) => Value::String(String::from_utf16_lossy(units)),
        D::Array(items) => Value::Array(items.borrow().iter().map(to_json).collect()),
        D::Object(object) => {
            let object = object.borrow();
            let mut out = Map::new();
            for key in object.own_keys() {
                if let Some(value) = object.get(key) {
                    out.insert(String::from_utf16_lossy(key), to_json(value));
                }
            }
            Value::Object(out)
        }
    }
}

fn generated(name: &str) -> Vec<Value> {
    let mut realm = crate::data_values::Modules::default();
    let bindings = realm.load("packages/util/official-bundles/src/catalog.generated.ts").expect("generated catalog module");
    match to_json(&bindings[name]) {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

/// `OFFICIAL_ON_DEMAND_CATALOG`: `{ packageName, platforms?, meta: { title, description, icon } }`.
pub static OFFICIAL_ON_DEMAND_CATALOG: LazyLock<Vec<Value>> = LazyLock::new(|| generated("OFFICIAL_ON_DEMAND_CATALOG"));
/// `OFFICIAL_CONNECTOR_CATALOG`.
pub static OFFICIAL_CONNECTOR_CATALOG: LazyLock<Vec<Value>> = LazyLock::new(|| generated("OFFICIAL_CONNECTOR_CATALOG"));

/// A catalog entry's package name.
pub fn package_name(entry: &Value) -> &str {
    entry["packageName"].as_str().unwrap_or_default()
}

/// `bundleCatalogEntry(bundle)`: name, English display text or manifest
/// fallbacks, and selection.
pub fn bundle_catalog_entry(bundle: &Value) -> Value {
    let meta = bundle.get("meta");
    let english = |value: &Value| match value {
        Value::String(text) => Value::String(text.clone()),
        other => other.get("en").cloned().unwrap_or(Value::Null),
    };
    let title = meta.and_then(|m| m.get("title")).cloned().unwrap_or_else(|| bundle["name"].clone());
    let description = meta
        .and_then(|m| m.get("description"))
        .cloned()
        .or_else(|| bundle.get("description").cloned())
        .unwrap_or_else(|| Value::String(String::new()));
    let mut out = Map::new();
    out.insert("name".into(), bundle["name"].clone());
    out.insert("title".into(), english(&title));
    out.insert("description".into(), english(&description));
    out.insert("enabled".into(), bundle["enabled"].clone());
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_english_catalog_entries() {
        assert_eq!(
            bundle_catalog_entry(&json!({"name": "a", "enabled": true, "meta": {"title": {"en": "A", "zh": "甲"}, "description": "plain"}})),
            json!({"name": "a", "title": "A", "description": "plain", "enabled": true})
        );
        assert_eq!(
            bundle_catalog_entry(&json!({"name": "b", "enabled": false, "description": "manifest"})),
            json!({"name": "b", "title": "b", "description": "manifest", "enabled": false})
        );
        assert_eq!(bundle_catalog_entry(&json!({"name": "c", "enabled": false}))["description"], "");
    }

    #[test]
    fn reads_the_generated_catalogs() {
        let names: Vec<&str> = OFFICIAL_CONNECTOR_CATALOG.iter().map(package_name).collect();
        assert_eq!(names.first(), Some(&"@deepseek-ai/dsh-feishu"));
        assert_eq!(OFFICIAL_CONNECTOR_CATALOG.len(), 7);
        let titles: Vec<&str> = OFFICIAL_CONNECTOR_CATALOG.iter().map(|e| e["meta"]["title"]["en"].as_str().unwrap()).collect();
        assert_eq!(titles, ["Feishu", "WeCom", "DingTalk", "Tencent Meeting", "Notion", "Tencent Docs", "Linear"]);
        assert_eq!(package_name(&OFFICIAL_ON_DEMAND_CATALOG[0]), "@deepseek-ai/dsh-subagent-claude-code");
        assert!(is_protected("@deepseek-ai/dsh-hmr") && !is_protected("x"));
    }
}
