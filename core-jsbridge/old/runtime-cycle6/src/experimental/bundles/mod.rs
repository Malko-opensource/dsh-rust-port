//! Bundle packages as profile data: `cua-bundle`, `office-frame-forwarding-bundle`
//! and the standalone `cua-mcp` composition. Each bundle is only a
//! `cordis.patch.yml` insert list; the original YAML is kept byte for byte
//! (`*.patch.yml` beside this file) for the integrator's profile composition,
//! and [`rows`] gives the same rows as data. This module loads nothing.
//!
//! `disabled` keeps the original `!!js` expression text; the only expressions
//! the cua bundles use are `process.platform !== '<platform>'`, evaluated by
//! [`PatchRow::disabled_on`] with Node's platform names.

/// `packages/experimental/cua-bundle/cordis.patch.yml`.
pub const CUA_BUNDLE_PATCH: &str = include_str!("cua-bundle.patch.yml");
/// `packages/experimental/office-frame-forwarding-bundle/cordis.patch.yml`.
pub const OFFICE_FRAME_FORWARDING_BUNDLE_PATCH: &str =
    include_str!("office-frame-forwarding-bundle.patch.yml");
/// `packages/experimental/cua-mcp/cordis.patch.yml` (the Computer Use MCP application profile).
pub const CUA_MCP_PATCH: &str = include_str!("cua-mcp.patch.yml");

/// One inserted row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatchRow {
    pub id: &'static str,
    pub name: &'static str,
    /// The `!!js` expression of `disabled`, when present.
    pub disabled: Option<&'static str>,
    /// The row's `config` as JSON text, when present.
    pub config: Option<&'static str>,
}

impl PatchRow {
    /// Evaluate `disabled` for a Node platform name (`win32`, `darwin`, `linux`).
    /// `None` for an expression other than `process.platform !== '<p>'`.
    pub fn disabled_on(&self, platform: &str) -> Option<bool> {
        let Some(expression) = self.disabled else {
            return Some(false);
        };
        let target = expression
            .strip_prefix("process.platform !== '")?
            .strip_suffix('\'')?;
        Some(platform != target)
    }
}

const fn row(id: &'static str, name: &'static str) -> PatchRow {
    PatchRow {
        id,
        name,
        disabled: None,
        config: None,
    }
}

/// The insert rows of a bundle, in patch order.
pub fn rows(bundle: &str) -> Option<Vec<PatchRow>> {
    match bundle {
        "cua-bundle" => Some(vec![
            row("cua-provider-registry", "@deepseek-ai/dsh-computer-use"),
            PatchRow {
                disabled: Some("process.platform !== 'darwin'"),
                config: Some(r#"{"agentPreset":"ptc"}"#),
                ..row("cua-macos", "@deepseek-ai/dsh-cua-macos")
            },
            PatchRow {
                disabled: Some("process.platform !== 'win32'"),
                config: Some(r#"{"agentPreset":"ptc"}"#),
                ..row("cua-windows", "@deepseek-ai/dsh-cua-windows")
            },
            row("ui-cua", "@deepseek-ai/dsh-cua"),
        ]),
        "office-frame-forwarding-bundle" => Some(vec![
            row("frame-forwarding", "@deepseek-ai/dsh-frame-forwarding"),
            row(
                "office-preview",
                "@deepseek-ai/dsh-client-ui-office-frame-forwarding",
            ),
        ]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // cua-bundle/tests/platform.spec.ts: the native provider row is enabled only on its own platform.
    #[test]
    fn selects_the_native_provider_per_platform() {
        let rows = rows("cua-bundle").unwrap();
        for platform in ["darwin", "win32", "linux"] {
            let enabled: Vec<_> = rows
                .iter()
                .filter(|r| r.disabled_on(platform) == Some(false))
                .map(|r| r.name)
                .collect();
            assert!(
                enabled.contains(&"@deepseek-ai/dsh-cua")
                    && enabled.contains(&"@deepseek-ai/dsh-computer-use")
            );
            assert_eq!(
                enabled.contains(&"@deepseek-ai/dsh-cua-macos"),
                platform == "darwin"
            );
            assert_eq!(
                enabled.contains(&"@deepseek-ai/dsh-cua-windows"),
                platform == "win32"
            );
        }
    }

    /// Parse the kept YAML's ordered insert rows (`loadOverlayPatches(...).flatMap(p => p.insert)`).
    fn parsed_rows(text: &str) -> Vec<PatchRow> {
        use yaml_rust2::{Yaml, YamlLoader};
        fn leak(text: String) -> &'static str {
            Box::leak(text.into_boxed_str())
        }
        fn json(value: &Yaml) -> serde_json::Value {
            match value {
                Yaml::Hash(hash) => serde_json::Value::Object(
                    hash.iter()
                        .map(|(k, v)| (k.as_str().unwrap().to_owned(), json(v)))
                        .collect(),
                ),
                Yaml::String(text) => serde_json::Value::String(text.clone()),
                other => panic!("unexpected config value {other:?}"),
            }
        }
        let documents = YamlLoader::load_from_str(text).unwrap();
        let mut out = Vec::new();
        for patch in documents[0].as_vec().unwrap() {
            for row in patch["insert"].as_vec().unwrap() {
                let hash = row.as_hash().unwrap();
                for key in hash.keys() {
                    assert!(
                        ["id", "name", "disabled", "config"].contains(&key.as_str().unwrap()),
                        "unexpected row key {key:?}"
                    );
                }
                let disabled = match &row["disabled"] {
                    Yaml::BadValue => None,
                    Yaml::String(text) => Some(leak(text.clone())),
                    other => panic!("unexpected disabled {other:?}"),
                };
                let config = match &row["config"] {
                    Yaml::BadValue => None,
                    value => Some(leak(json(value).to_string())),
                };
                out.push(PatchRow {
                    id: leak(row["id"].as_str().unwrap().to_owned()),
                    name: leak(row["name"].as_str().unwrap().to_owned()),
                    disabled,
                    config,
                });
            }
        }
        out
    }

    // office-frame-forwarding-bundle/tests/composition.spec.ts: the parsed, ordered rows of the kept YAML.
    #[test]
    fn rows_match_the_kept_patches() {
        assert_eq!(
            rows("office-frame-forwarding-bundle")
                .unwrap()
                .iter()
                .map(|r| (r.id, r.name))
                .collect::<Vec<_>>(),
            [
                ("frame-forwarding", "@deepseek-ai/dsh-frame-forwarding"),
                (
                    "office-preview",
                    "@deepseek-ai/dsh-client-ui-office-frame-forwarding"
                )
            ]
        );
        for (bundle, text) in [
            ("cua-bundle", CUA_BUNDLE_PATCH),
            (
                "office-frame-forwarding-bundle",
                OFFICE_FRAME_FORWARDING_BUNDLE_PATCH,
            ),
        ] {
            assert_eq!(parsed_rows(text), rows(bundle).unwrap(), "{bundle}");
        }
        assert!(CUA_MCP_PATCH.contains("id: cua-mcp-provider-windows"));
    }
}
