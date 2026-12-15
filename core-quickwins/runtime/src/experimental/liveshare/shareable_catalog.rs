//! Port of `src/host/shareable-catalog.ts`: the installed-plugin Remote methods a share may offer
//! its viewers, read from the Host's local Typert registry snapshot.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::experimental::liveshare_protocol::js_json::{self, JsJson};

/// Namespaces whose methods never enter the share catalog (`EXCLUDED_SHARE_NAMESPACES`).
pub const EXCLUDED_SHARE_NAMESPACES: [&str; 26] = [
    "session",
    "workspace",
    "workspaceFiles",
    "terminal",
    "settings",
    "credentials",
    "account",
    "job",
    "goals",
    "schedule",
    "subagents",
    "userQuestions",
    "messageFeedback",
    "llm",
    "pluginManager",
    "pluginMarket",
    "pluginRegistryProbe",
    "directoryPicker",
    "fileUploads",
    "skills",
    "toolResults",
    "remoteAccess",
    "sessionFeedback",
    "sessionReferenceResolver",
    "agentPresets",
    "liveshareShares",
];

/// Languages the owner-facing dialog can display.
const TITLE_LANGUAGES: [&str; 8] = ["en", "zh", "ja", "es", "fr", "de", "ru", "pt"];

/// What one package contributes to a catalog group (`PluginMetadata`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PluginMetadata {
    pub package: Option<String>,
    /// Localized titles keyed by language, in reading order: a held JSON object of strings.
    pub titles: Option<JsJson>,
    /// Feature bundle that introduces this component; components of one bundle share a row.
    pub bundle: Option<String>,
    pub core: bool,
}

/// One local invocation descriptor (`ShareableEndpointRegistry.list()` entry).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndpointDescriptor {
    pub id: String,
    pub namespace: String,
    pub method: String,
    pub description: Option<String>,
}

/// One plugin's offered Remote methods (`ShareCapabilityGroup`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShareCapabilityGroup {
    pub plugin: String,
    pub package: Option<String>,
    /// Held JSON object (see [`PluginMetadata::titles`]).
    pub titles: Option<JsJson>,
    /// Sorted by UTF-16 code units.
    pub endpoints: Vec<String>,
    /// Held JSON object of endpoint descriptions.
    pub descriptions: Option<JsJson>,
}

impl ShareCapabilityGroup {
    /// The group as held JSON.
    pub fn to_value(&self) -> JsJson {
        let mut m = Map::new();
        let plain = |text: &str| Value::String(held_plain(text));
        m.insert("plugin".into(), plain(&self.plugin));
        if let Some(package) = &self.package {
            m.insert("package".into(), plain(package));
        }
        if let Some(titles) = &self.titles {
            m.insert("titles".into(), js_json::deep_clone(titles));
        }
        m.insert(
            "endpoints".into(),
            Value::Array(self.endpoints.iter().map(|e| plain(e)).collect()),
        );
        if let Some(descriptions) = &self.descriptions {
            m.insert("descriptions".into(), js_json::deep_clone(descriptions));
        }
        JsJson::from_held(Value::Object(m))
    }
}

/// `packageRoot(packageName, searchPaths)`: the first search path whose `<name>/package.json`
/// names the package.
pub fn package_root(package_name: &str, search_paths: &[PathBuf]) -> Option<PathBuf> {
    for search_path in search_paths {
        let directory = search_path.join(package_name);
        let manifest = directory.join("package.json");
        let Ok(bytes) = std::fs::read(&manifest) else {
            continue;
        };
        // `manifest.name === packageName`, between JavaScript strings: the manifest is read held,
        // so a lone unit never equals the U+FFFD a plain read would make of it.
        let name = js_json::parse(&String::from_utf8_lossy(&bytes))
            .and_then(|m| m.get("name").and_then(js_json::js_str).map(str::to_owned));
        if name.as_deref() == Some(held_plain(package_name).as_str()) {
            return Some(directory);
        }
    }
    None
}

/// `require.resolve.paths(name)` from a directory: each ancestor's `node_modules`, nearest first.
pub fn node_module_paths(from: &Path) -> Vec<PathBuf> {
    from.ancestors()
        .filter(|dir| dir.file_name().is_none_or(|name| name != "node_modules"))
        .map(|dir| dir.join("node_modules"))
        .collect()
}

/// Plain Rust text in held form (a literal marker doubled).
fn held_plain(text: &str) -> String {
    text.replace('\u{FDD0}', "\u{FDD0}\u{FDD0}")
}

/// `readTitles(root)`: `meta.title` of each `locale/<language>.json`, as held text (a lone unit
/// stays as `JSON.parse` keeps it).
pub fn read_titles(root: &Path) -> Option<JsJson> {
    let mut titles = Map::new();
    for language in TITLE_LANGUAGES {
        let Ok(bytes) = std::fs::read(root.join("locale").join(format!("{language}.json"))) else {
            continue;
        };
        let title = js_json::parse(&String::from_utf8_lossy(&bytes)).and_then(|v| {
            v.get("meta")
                .and_then(|m| m.get("title"))
                .and_then(js_json::js_str)
                .map(str::to_owned)
        });
        if let Some(title) = title.filter(|t| !t.is_empty()) {
            titles.insert(language.into(), title.into());
        }
    }
    (!titles.is_empty()).then(|| JsJson::from_held(Value::Object(titles)))
}

/// `readPluginMetadata(packageName)` against the given search paths.
pub fn read_plugin_metadata(package_name: &str, search_paths: &[PathBuf]) -> PluginMetadata {
    let titles = package_root(package_name, search_paths).and_then(|root| read_titles(&root));
    PluginMetadata {
        package: Some(package_name.into()),
        titles,
        ..PluginMetadata::default()
    }
}

/// `String.prototype.localeCompare` in the host's default locale.
pub fn locale_compare(left: &str, right: &str) -> Ordering {
    match crate::js_text::collator(&crate::js_text::host_locale()) {
        Ok(collator) => collator.compare(left, right),
        Err(_) => left.cmp(right),
    }
}

/// `Array.prototype.sort()` order: UTF-16 code units.
pub fn utf16_cmp(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// `shareableViewerCatalog(local, readMetadata)`: one group per included namespace (or feature
/// bundle), sorted by plugin, endpoints sorted.
pub fn shareable_viewer_catalog(
    local: Option<&[EndpointDescriptor]>,
    read_metadata: &mut dyn FnMut(&str) -> PluginMetadata,
) -> Vec<ShareCapabilityGroup> {
    let Some(local) = local else {
        return Vec::new();
    };
    struct Group {
        metadata: PluginMetadata,
        endpoints: Vec<String>,
        descriptions: IndexMap<String, String>,
    }
    let mut by_plugin: IndexMap<String, Group> = IndexMap::new();
    for descriptor in local {
        let namespace = &descriptor.namespace;
        if namespace.is_empty()
            || descriptor.method.is_empty()
            || EXCLUDED_SHARE_NAMESPACES.contains(&namespace.as_str())
        {
            continue;
        }
        // `indexOf('#') > 0`.
        let package_name = descriptor
            .id
            .find('#')
            .filter(|&at| at > 0)
            .map(|at| &descriptor.id[..at]);
        let metadata =
            package_name.map_or_else(PluginMetadata::default, |name| read_metadata(name));
        if metadata.core {
            continue;
        }
        let key = metadata.bundle.clone().unwrap_or_else(|| namespace.clone());
        let group = by_plugin.entry(key).or_insert_with(|| Group {
            metadata,
            endpoints: Vec::new(),
            descriptions: IndexMap::new(),
        });
        let endpoint = format!("{namespace}/{}", descriptor.method);
        if !group.endpoints.contains(&endpoint) {
            group.endpoints.push(endpoint.clone());
        }
        if let Some(description) = descriptor.description.as_ref().filter(|d| !d.is_empty()) {
            group.descriptions.insert(endpoint, description.clone());
        }
    }
    let mut groups: Vec<ShareCapabilityGroup> = by_plugin
        .into_iter()
        .map(|(plugin, group)| {
            let mut endpoints = group.endpoints;
            endpoints.sort_by(|a, b| utf16_cmp(a, b));
            let mut descriptions: Vec<(String, String)> = group.descriptions.into_iter().collect();
            descriptions.sort_by(|a, b| locale_compare(&a.0, &b.0));
            ShareCapabilityGroup {
                plugin,
                package: group.metadata.package,
                titles: group.metadata.titles,
                endpoints,
                descriptions: (!descriptions.is_empty()).then(|| {
                    JsJson::from_plain(Value::Object(
                        descriptions
                            .into_iter()
                            .map(|(k, v)| (k, Value::String(v)))
                            .collect(),
                    ))
                }),
            }
        })
        .collect();
    groups.sort_by(|a, b| locale_compare(&a.plugin, &b.plugin));
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn registry_of(package: &str, names: &[&str]) -> Vec<EndpointDescriptor> {
        names
            .iter()
            .map(|name| {
                let (namespace, method) = name.split_once('/').unwrap();
                EndpointDescriptor {
                    id: format!("{package}#{name}"),
                    namespace: namespace.into(),
                    method: method.into(),
                    description: None,
                }
            })
            .collect()
    }

    fn descriptor(id: &str, namespace: &str, method: &str) -> EndpointDescriptor {
        EndpointDescriptor {
            id: id.into(),
            namespace: namespace.into(),
            method: method.into(),
            description: None,
        }
    }

    fn catalog(local: &[EndpointDescriptor], metadata: PluginMetadata) -> Vec<Value> {
        shareable_viewer_catalog(Some(local), &mut |_| metadata.clone())
            .iter()
            .map(|group| group.to_value().into_plain())
            .collect()
    }

    fn package(name: &str) -> PluginMetadata {
        PluginMetadata {
            package: Some(name.into()),
            ..PluginMetadata::default()
        }
    }

    // shareable-catalog.spec.ts
    #[test]
    fn groups_by_namespace_with_package_titles_and_descriptions() {
        let fixture = registry_of(
            "@fixture/plugins",
            &[
                "forgePanel/follow",
                "forgePanel/changeRequestStates",
                "mekGit/getGraph",
            ],
        );
        assert_eq!(
            catalog(&fixture, package("@fixture/plugins")),
            [
                json!({"plugin": "forgePanel", "package": "@fixture/plugins", "endpoints": ["forgePanel/changeRequestStates", "forgePanel/follow"]}),
                json!({"plugin": "mekGit", "package": "@fixture/plugins", "endpoints": ["mekGit/getGraph"]}),
            ]
        );
        assert_eq!(
            catalog(
                &[descriptor("plain", "mekGit", "getGraph")],
                package("ignored")
            ),
            [json!({"plugin": "mekGit", "endpoints": ["mekGit/getGraph"]})]
        );
        let titled = PluginMetadata {
            titles: Some(JsJson::from_plain(json!({"en": "Mek Git"}))),
            ..package("mekGit-pkg")
        };
        let mek = registry_of("@fixture/plugins", &["mekGit/getGraph"]);
        assert_eq!(
            catalog(&mek, titled),
            [
                json!({"plugin": "mekGit", "package": "mekGit-pkg", "titles": {"en": "Mek Git"}, "endpoints": ["mekGit/getGraph"]})
            ]
        );
        assert_eq!(
            catalog(&mek, PluginMetadata::default()),
            [json!({"plugin": "mekGit", "endpoints": ["mekGit/getGraph"]})]
        );
        let empties = [
            descriptor("x#/method", "", "method"),
            descriptor("x#ns/", "ns", ""),
            descriptor("x#ns/ok", "ns", "ok"),
        ];
        assert_eq!(
            catalog(&empties, PluginMetadata::default()),
            [json!({"plugin": "ns", "endpoints": ["ns/ok"]})]
        );
        let mut described = vec![
            descriptor("@fixture/plugins#mekGit/getGraph", "mekGit", "getGraph"),
            descriptor("@fixture/plugins#mekGit/reset", "mekGit", "reset"),
        ];
        described[0].description = Some("Read the graph".into());
        assert_eq!(
            catalog(&described, package("@fixture/plugins")),
            [
                json!({"plugin": "mekGit", "package": "@fixture/plugins", "endpoints": ["mekGit/getGraph", "mekGit/reset"], "descriptions": {"mekGit/getGraph": "Read the graph"}})
            ]
        );
        assert!(shareable_viewer_catalog(None, &mut |_| PluginMetadata::default()).is_empty());
    }

    #[test]
    fn exclusions_core_bundles_and_feature_bundles() {
        for namespace in [
            "session",
            "workspaceFiles",
            "settings",
            "credentials",
            "terminal",
            "pluginManager",
            "liveshareShares",
        ] {
            assert!(
                EXCLUDED_SHARE_NAMESPACES.contains(&namespace),
                "{namespace}"
            );
        }
        let mixed = registry_of(
            "@fixture/plugins",
            &["session/page", "settings/mutate", "mekGit/getGraph"],
        );
        assert_eq!(
            catalog(&mixed, package("@fixture/plugins")),
            [
                json!({"plugin": "mekGit", "package": "@fixture/plugins", "endpoints": ["mekGit/getGraph"]})
            ]
        );
        let experimental = registry_of(
            "@fixture/plugins",
            &[
                "forgePanel/follow",
                "cuaAccess/applications",
                "dynamicCordisRunner/invoke",
                "mekGit/writeThing",
            ],
        );
        let plugins: Vec<_> = catalog(&experimental, PluginMetadata::default())
            .iter()
            .map(|g| g["plugin"].clone())
            .collect();
        assert_eq!(
            plugins,
            [
                json!("cuaAccess"),
                json!("dynamicCordisRunner"),
                json!("forgePanel"),
                json!("mekGit")
            ]
        );
        let core = PluginMetadata {
            bundle: Some("@deepseek-ai/dsh-web-app".into()),
            core: true,
            ..package("@fixture/core")
        };
        assert!(catalog(&registry_of("@fixture/plugins", &["webRuntime/info"]), core).is_empty());
        let bundle = PluginMetadata {
            bundle: Some("@fixture/bundle".into()),
            titles: Some(JsJson::from_plain(json!({"zh": "变更请求与工作树"}))),
            ..package("@fixture/bundle")
        };
        let local = [
            descriptor("@fixture/bundle#forgePanel/follow", "forgePanel", "follow"),
            descriptor("@fixture/bundle#worktree/create", "worktree", "create"),
        ];
        assert_eq!(
            catalog(&local, bundle),
            [
                json!({"plugin": "@fixture/bundle", "package": "@fixture/bundle", "titles": {"zh": "变更请求与工作树"}, "endpoints": ["forgePanel/follow", "worktree/create"]})
            ]
        );
    }

    fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for (path, contents) in files {
            let target = root.path().join(path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, contents).unwrap();
        }
        root
    }

    #[test]
    fn package_roots_and_titles_are_read_from_disk() {
        let manifest = "node_modules/@fixture/plugins/package.json";
        let found = tree(&[(manifest, r#"{"name":"@fixture/plugins"}"#)]);
        let modules = found.path().join("node_modules");
        assert_eq!(
            package_root("@fixture/plugins", &[modules.clone()]),
            Some(modules.join("@fixture/plugins"))
        );
        for other in [r#"{"name":"@other/plugins"}"#, "{not json"] {
            let root = tree(&[(manifest, other)]);
            assert_eq!(
                package_root("@fixture/plugins", &[root.path().join("node_modules")]),
                None
            );
        }
        let empty = tree(&[]);
        assert_eq!(
            package_root(
                "@fixture/plugins",
                &[
                    empty.path().join("node_modules"),
                    empty.path().join("other")
                ]
            ),
            None
        );
        assert_eq!(package_root("@fixture/plugins", &[]), None);
        // The resolver's paths from a nested directory, nearest first, skipping `node_modules` itself.
        assert_eq!(
            node_module_paths(Path::new("/a/node_modules/b")),
            [
                PathBuf::from("/a/node_modules/b/node_modules"),
                PathBuf::from("/a/node_modules"),
                PathBuf::from("/node_modules")
            ]
        );
        let locales = tree(&[
            ("locale/en.json", r#"{"meta":{"title":"Mek Git"}}"#),
            ("locale/zh.json", r#"{"meta":{"title":"Mek 仓库"}}"#),
            ("locale/ja.json", "{not json"),
            ("locale/es.json", r#"{"meta":{"title":42}}"#),
            ("locale/fr.json", r#"{"meta":{"title":""}}"#),
        ]);
        assert_eq!(
            read_titles(locales.path()),
            Some(JsJson::from_plain(
                json!({"en": "Mek Git", "zh": "Mek 仓库"})
            ))
        );
        let untitled = tree(&[("locale/en.json", r#"{"meta":{}}"#)]);
        assert_eq!(read_titles(untitled.path()), None);
        let metadata = read_plugin_metadata("@fixture/plugins", &[modules]);
        assert_eq!(metadata, package("@fixture/plugins"));
    }

    /// Codex a6: a locale title keeps its lone unit, and a manifest name with a lone unit is not
    /// the requested name with U+FFFD in its place.
    #[test]
    fn titles_and_names_compare_as_javascript_strings() {
        let root = tree(&[
            ("locale/en.json", r#"{"meta":{"title":"Mek \ud800"}}"#),
            ("locale/zh.json", r#"{"meta":{"title":1e400}}"#),
            ("p\u{FFFD}/package.json", r#"{"name":"p\ud800"}"#),
            ("q/package.json", r#"{"name":"q"}"#),
        ]);
        let titles = read_titles(root.path()).unwrap();
        assert_eq!(js_json::stringify(&titles), r#"{"en":"Mek \ud800"}"#);
        let search = [root.path().to_path_buf()];
        assert_eq!(package_root("p\u{FFFD}", &search), None);
        assert_eq!(package_root("q", &search), Some(root.path().join("q")));
    }
}
