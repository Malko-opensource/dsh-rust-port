//! Port of `src/host/bundle-titles.ts`: user-facing bundle titles for the packages that register
//! Remote methods.

use indexmap::IndexMap;

use serde_json::{Map, Value};

use crate::experimental::liveshare_protocol::js_json::{self, JsJson};

/// Bundles the pinned `PROFILE_TEMPLATES` select (`CORE_BUNDLES`): application plumbing, never
/// separately installable features.
pub const CORE_BUNDLES: [&str; 6] = [
    "@deepseek-ai/dsh-base",
    "@deepseek-ai/dsh-acp-app",
    "@deepseek-ai/dsh-web-app",
    "@deepseek-ai/dsh-headless",
    "@deepseek-ai/dsh-sdk-app",
    "@deepseek-ai/dsh-sdk-minimal",
];

/// One bundle that introduces component packages (`BundleTitleEntry`).
#[derive(Clone, Debug, PartialEq)]
pub struct BundleTitleEntry {
    pub name: String,
    /// Titles keyed by lowercase language id: a held JSON object of strings.
    pub titles: Option<JsJson>,
    pub core: bool,
}

/// `normalizeTitle(title)`: a string is the English title; a map keeps its nonempty strings.
fn normalize_title(title: Option<&Value>) -> Option<Map<String, Value>> {
    match title? {
        Value::String(title) if title.is_empty() => None,
        Value::String(title) => Some(Map::from_iter([("en".to_owned(), title.clone().into())])),
        Value::Object(map) => {
            let mut record = Map::new();
            for (language, value) in object_entries(map) {
                if let Some(text) = value.as_str().filter(|t| !t.is_empty()) {
                    // `toLowerCase()`; a later key that lowers to the same id replaces the value.
                    record.insert(language.to_lowercase(), text.into());
                }
            }
            (!record.is_empty()).then_some(record)
        }
        // Arrays are objects to `typeof`; `Object.entries` reads their indexes.
        Value::Array(items) => {
            let mut record = Map::new();
            for (index, value) in items.iter().enumerate() {
                if let Some(text) = value.as_str().filter(|t| !t.is_empty()) {
                    record.insert(index.to_string(), text.into());
                }
            }
            (!record.is_empty()).then_some(record)
        }
        _ => None,
    }
}

/// `Object.entries` order: array-index keys ascending, then the other keys in insertion order.
pub fn object_entries(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let index = |key: &str| -> Option<u32> {
        let n: u32 = key.parse().ok()?;
        (n != u32::MAX && n.to_string() == key).then_some(n)
    };
    let mut entries: Vec<(&String, &Value)> = map.iter().collect();
    entries.sort_by_key(|(key, _)| index(key).map_or((1, 0), |n| (0, n)));
    entries
}

/// `bundleTitleMap(bundles)`: component package name to the bundle that introduces it. `bundles`
/// is the plugin manager's bundle catalog as JSON (`name`, `meta.title`, `rows[].moduleName`).
pub fn bundle_title_map(bundles: &[Value]) -> IndexMap<String, BundleTitleEntry> {
    let mut mapped = IndexMap::new();
    for bundle in bundles {
        let Some(name) = bundle
            .get("name")
            .and_then(Value::as_str)
            .filter(|n| !n.is_empty())
        else {
            continue;
        };
        let core = CORE_BUNDLES.contains(&name);
        let titles = normalize_title(bundle.get("meta").and_then(|m| m.get("title")))
            .map(|titles| JsJson::from_plain(Value::Object(titles)));
        if titles.is_none() && !core {
            continue;
        }
        let entry = BundleTitleEntry {
            name: name.into(),
            titles,
            core,
        };
        for row in bundle
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(module) = row
                .get("moduleName")
                .and_then(Value::as_str)
                .filter(|m| !m.is_empty())
            {
                mapped.insert(module.to_owned(), entry.clone());
            }
        }
    }
    mapped
}

/// `bundleTitlesOf(manager)`: the map, or an empty one when the catalog cannot be read.
pub fn bundle_titles_of(
    list_bundles: impl FnOnce() -> Result<Vec<Value>, String>,
) -> IndexMap<String, BundleTitleEntry> {
    list_bundles().map_or_else(
        |_| IndexMap::new(),
        |bundles| {
            let titles = bundle_title_map(&bundles);
            // The catalog's other fields can be any depth: drop it without recursion.
            bundles.into_iter().for_each(js_json::dispose);
            titles
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(name: &str, core: bool, titles: Option<Value>) -> BundleTitleEntry {
        BundleTitleEntry {
            name: name.into(),
            titles: titles.map(JsJson::from_plain),
            core,
        }
    }

    // bundle-titles.spec.ts
    #[test]
    fn rows_map_to_their_bundle_and_profile_bundles_are_core() {
        let titles = bundle_title_map(&[
            json!({"name": "@deepseek-ai/dsh-base", "meta": {"title": "DSH"}, "rows": [{"moduleName": "@fixture/base-component"}]}),
            json!({"name": "@fixture/forge-bundle", "meta": {"title": {"zh": "变更请求与工作树", "en": "Change requests"}},
                "rows": [{"moduleName": "@deepseek-ai/dsh-experimental-client-ui-forge"}]}),
        ]);
        assert_eq!(
            titles["@fixture/base-component"],
            entry("@deepseek-ai/dsh-base", true, Some(json!({"en": "DSH"})))
        );
        assert_eq!(
            titles["@deepseek-ai/dsh-experimental-client-ui-forge"],
            entry(
                "@fixture/forge-bundle",
                false,
                Some(json!({"zh": "变更请求与工作树", "en": "Change requests"}))
            )
        );
    }

    #[test]
    fn unusable_titles_rows_and_names_are_skipped() {
        let titles = bundle_title_map(&[
            json!({"name": "@fixture/string-bundle", "meta": {"title": "String bundle"}, "rows": [{"moduleName": "@fixture/component"}]}),
            json!({"name": "@fixture/no-title", "rows": [{"moduleName": "@fixture/untitled"}]}),
            json!({"name": "@fixture/empty-title", "meta": {"title": ""}, "rows": [{"moduleName": "@fixture/empty"}]}),
            json!({"name": "@fixture/empty-row", "meta": {"title": "Empty row"}, "rows": [{"moduleName": ""}, {}]}),
            json!({"name": "@fixture/mixed-title", "meta": {"title": {"en": "Mixed", "zh": ""}}, "rows": [{"moduleName": "@fixture/mixed"}]}),
            json!({"name": "@fixture/unusable-title", "meta": {"title": {"zh": 3}}, "rows": [{"moduleName": "@fixture/unusable"}]}),
        ]);
        assert_eq!(
            titles["@fixture/component"],
            entry(
                "@fixture/string-bundle",
                false,
                Some(json!({"en": "String bundle"}))
            )
        );
        assert_eq!(
            titles["@fixture/mixed"],
            entry("@fixture/mixed-title", false, Some(json!({"en": "Mixed"})))
        );
        for skipped in [
            "@fixture/untitled",
            "@fixture/empty",
            "@fixture/unusable",
            "",
        ] {
            assert!(!titles.contains_key(skipped), "{skipped}");
        }
        assert!(bundle_title_map(&[json!({"name": "", "rows": []})]).is_empty());
        let core = bundle_title_map(&[
            json!({"name": "@deepseek-ai/dsh-base", "rows": [{"moduleName": "@fixture/base-component"}]}),
            json!({"name": "@fixture/rows-less", "meta": {"title": "Rows-less"}}),
        ]);
        assert_eq!(
            core.into_iter().collect::<Vec<_>>(),
            [(
                "@fixture/base-component".to_owned(),
                entry("@deepseek-ai/dsh-base", true, None)
            )]
        );
        assert!(bundle_titles_of(|| Err("not mounted".into())).is_empty());
    }
}
