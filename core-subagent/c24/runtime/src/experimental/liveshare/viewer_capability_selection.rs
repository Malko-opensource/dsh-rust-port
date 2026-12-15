//! Port of `src/host/viewer-capability-selection.ts`: read an owner's per-plugin viewer policies
//! against the live catalog of plugin offers (`readViewerPluginPolicies`).

use indexmap::IndexMap;
use serde_json::{Map, Value};

use super::wire_json::is_record;
use crate::experimental::liveshare_protocol::js_json::{js_str, JsJson};
use crate::experimental::liveshare_protocol::js_string::units;

/// `ViewerPluginPolicyRefusal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyRefusal {
    InvalidCapabilities,
    UnknownPlugin(String),
    EndpointNotOffered { plugin: String, endpoint: String },
}

/// `endpointNames(value)`: a list of non-empty strings.
fn endpoint_names(value: Option<&Value>) -> Option<Vec<String>> {
    let list = value?.as_array()?;
    list.iter()
        .map(|name| js_str(name).filter(|n| !n.is_empty()).map(str::to_owned))
        .collect()
}

/// `readViewerPluginPolicies(offered, input)`. `offered` is the catalog (`ShareCapabilityGroup[]`,
/// `{ plugin, endpoints }` each); `Ok(None)` is an accepted empty selection. Policies come back in
/// catalog order, as held JSON objects.
pub fn read_viewer_plugin_policies(
    offered: &Value,
    input: &JsJson,
) -> Result<Option<Vec<JsJson>>, PolicyRefusal> {
    let Some(entries) = input.as_held().as_array() else {
        return Err(PolicyRefusal::InvalidCapabilities);
    };
    let groups: Vec<&Value> = offered.as_array().map(|g| g.iter().collect()).unwrap_or_default();
    // `new Map(offered.map(group => [group.plugin, group.endpoints]))`: a later group wins.
    let mut offered_by_plugin: IndexMap<String, Option<&Value>> = IndexMap::new();
    for group in &groups {
        if let Some(plugin) = group.get("plugin").and_then(js_str) {
            offered_by_plugin.insert(plugin.to_owned(), group.get("endpoints"));
        }
    }
    let mut accepted: IndexMap<String, Value> = IndexMap::new();
    for entry in entries {
        if !is_record(entry) {
            return Err(PolicyRefusal::InvalidCapabilities);
        }
        let Some(plugin) = entry.get("plugin").and_then(js_str).filter(|p| !p.is_empty()) else {
            return Err(PolicyRefusal::InvalidCapabilities);
        };
        let Some(endpoints) = offered_by_plugin.get(plugin).copied().flatten() else {
            return Err(PolicyRefusal::UnknownPlugin(plugin.to_owned()));
        };
        let mode = entry.get("mode").and_then(js_str);
        match mode {
            Some("all") => {
                let mut policy = Map::new();
                policy.insert("plugin".into(), plugin.into());
                policy.insert("mode".into(), "all".into());
                accepted.insert(plugin.to_owned(), Value::Object(policy));
                continue;
            }
            Some("none") => continue,
            Some("selected") => {}
            _ => return Err(PolicyRefusal::InvalidCapabilities),
        }
        let Some(named) = endpoint_names(entry.get("endpoints")) else {
            return Err(PolicyRefusal::InvalidCapabilities);
        };
        let offers: Vec<&str> = endpoints
            .as_array()
            .map(|list| list.iter().filter_map(js_str).collect())
            .unwrap_or_default();
        let mut selected: Vec<String> = Vec::new();
        for endpoint in named {
            if !offers.contains(&endpoint.as_str()) {
                return Err(PolicyRefusal::EndpointNotOffered {
                    plugin: plugin.to_owned(),
                    endpoint,
                });
            }
            if !selected.contains(&endpoint) {
                selected.push(endpoint);
            }
        }
        if !selected.is_empty() {
            // `Array#sort()` compares UTF-16 code units.
            selected.sort_by(|a, b| units(a).cmp(&units(b)));
            let mut policy = Map::new();
            policy.insert("plugin".into(), plugin.into());
            policy.insert("mode".into(), "selected".into());
            policy.insert(
                "endpoints".into(),
                Value::Array(selected.into_iter().map(Value::String).collect()),
            );
            accepted.insert(plugin.to_owned(), Value::Object(policy));
        }
    }
    let selection: Vec<JsJson> = groups
        .iter()
        .filter_map(|group| {
            let plugin = group.get("plugin").and_then(js_str)?;
            accepted.get(plugin).cloned().map(JsJson::from_held)
        })
        .collect();
    Ok((!selection.is_empty()).then_some(selection))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(offered: Value, input: Value) -> Result<Option<Vec<Value>>, PolicyRefusal> {
        read_viewer_plugin_policies(&offered, &JsJson::from_plain(input))
            .map(|s| s.map(|list| list.into_iter().map(JsJson::into_plain).collect()))
    }

    #[test]
    fn reads_policies_against_the_offers_in_catalog_order() {
        let offers = json!([{"plugin": "files", "endpoints": ["files/list", "files/read"]},
            {"plugin": "git", "endpoints": ["git/log"]}]);
        assert_eq!(
            read(offers.clone(), json!([{"plugin": "git", "mode": "all"},
                {"plugin": "files", "mode": "selected", "endpoints": ["files/read", "files/list", "files/read"]}])),
            Ok(Some(vec![json!({"plugin": "files", "mode": "selected", "endpoints": ["files/list", "files/read"]}),
                json!({"plugin": "git", "mode": "all"})]))
        );
        // A later entry for the same plugin replaces the earlier one; `none` and an empty
        // selection drop nothing already accepted.
        assert_eq!(
            read(offers.clone(), json!([{"plugin": "files", "mode": "all"}, {"plugin": "files", "mode": "none"},
                {"plugin": "git", "mode": "selected", "endpoints": []}])),
            Ok(Some(vec![json!({"plugin": "files", "mode": "all"})]))
        );
        assert_eq!(read(offers.clone(), json!([])), Ok(None));
        for bad in [json!("files"), json!([1]), json!([{"plugin": ""}]), json!([{"plugin": "files", "mode": "some"}]),
            json!([{"plugin": "files", "mode": "selected"}]), json!([{"plugin": "files", "mode": "selected", "endpoints": [""]}])] {
            assert_eq!(read(offers.clone(), bad.clone()), Err(PolicyRefusal::InvalidCapabilities), "{bad}");
        }
        assert_eq!(read(offers.clone(), json!([{"plugin": "ghost", "mode": "all"}])),
            Err(PolicyRefusal::UnknownPlugin("ghost".into())));
        assert_eq!(read(offers, json!([{"plugin": "files", "mode": "selected", "endpoints": ["files/absent"]}])),
            Err(PolicyRefusal::EndpointNotOffered { plugin: "files".into(), endpoint: "files/absent".into() }));
    }
}
