use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[path = "desktop_release_contract.rs"]
mod desktop_release;

pub fn bundled_desktop_runtime_version() -> Result<&'static str, String> {
    validate_desktop_release()?;
    Ok(desktop_release::RELEASE_VERSION)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Package {
    pub manifest: String,
    pub installed: bool,
    pub exported_manifest: bool,
    pub patches: Vec<String>,
}

#[derive(Deserialize)]
pub struct ProfileTemplate {
    pub bundles: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct OfficialBundles {
    pub profile_templates: indexmap::IndexMap<String, ProfileTemplate>,
    pub installation_owned_profile_tuples: indexmap::IndexMap<String, Vec<String>>,
    pub retired_bundles: indexmap::IndexSet<String>,
    pub default_profile_bundles: Vec<String>,
    pub optional_bundles: Vec<String>,
    pub on_demand_bundles: Vec<String>,
    pub connector_bundles: Vec<String>,
}

pub fn official_bundles() -> &'static OfficialBundles {
    &CATALOG.profile.official
}

#[derive(Deserialize)]
pub(crate) struct Defaults {
    official: OfficialBundles,
    pub patch: String,
    pub workspace: String,
}

#[derive(Deserialize)]
pub(crate) struct Catalog {
    pub packages: BTreeMap<String, Package>,
    pub profile: Defaults,
    locales: BTreeMap<String, BTreeMap<String, String>>,
    icons: BTreeMap<String, String>,
    files: BTreeMap<String, [usize; 2]>,
}

const DATA: &[u8] = include_bytes!("../resources/package-data.bin");
const INDEX: &str = include_str!("../resources/package-index.json");

fn check_archive(index: &[u8], data: &[u8]) -> Result<(), String> {
    let hashes = [
        (index, desktop_release::INDEX_SHA256),
        (data, desktop_release::DATA_SHA256),
    ];
    if hashes
        .iter()
        .any(|(bytes, expected)| crate::digest::hex_sha256(bytes) != *expected)
    {
        return Err(desktop_release::INTEGRITY_ERROR.into());
    }
    Ok(())
}

pub(crate) fn validate_desktop_release() -> Result<(), String> {
    static READY: LazyLock<Result<(), String>> = LazyLock::new(|| {
        check_archive(INDEX.as_bytes(), DATA)?;
        let version = desktop_release::RELEASE_VERSION;
        let missing = |name| format!("{}{name}", desktop_release::MISSING_PACKAGE_PREFIX);
        for &name in desktop_release::REQUIRED_PACKAGES {
            let package = CATALOG
                .packages
                .get(name)
                .filter(|record| record.installed)
                .ok_or_else(|| missing(name))?;
            let manifest = object(&package.manifest)?;
            if manifest.get("name").and_then(Value::as_str) != Some(name)
                || manifest.get("version").and_then(Value::as_str) != Some(version)
            {
                return Err(missing(name));
            }
        }
        Ok(())
    });
    READY.clone()
}

pub(crate) static CATALOG: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(INDEX).expect("generated package resource index"));

pub(crate) fn bytes(path: &str) -> Result<&'static [u8], String> {
    CATALOG
        .files
        .get(path)
        .and_then(|&[start, size]| DATA.get(start..start.checked_add(size)?))
        .ok_or_else(|| format!("Missing package resource {path}"))
}

pub(crate) fn object(path: &str) -> Result<Map<String, Value>, String> {
    serde_json::from_slice(bytes(path)?).map_err(|e| format!("{path}: {e}"))
}

// ECMAScript String.prototype.trim uses WhiteSpace and LineTerminator.
pub(crate) fn nonempty(s: &str) -> bool {
    s.chars().any(|c| {
        !matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' |
        '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' |
        '\u{205f}' | '\u{3000}' | '\u{feff}')
    })
}

pub(crate) type PluginDictionaries = Vec<(String, Map<String, Value>)>;

pub(crate) fn dictionary(
    path: &str,
    document: &Map<String, Value>,
) -> Result<Map<String, Value>, String> {
    let mut result = Map::new();
    let Some(meta) = document.get("meta") else {
        return Ok(result);
    };
    let fields = meta
        .as_object()
        .ok_or_else(|| format!("{path}: meta must be an object"))?;
    for key in ["title", "description"] {
        if let Some(value) = fields.get(key) {
            let text = value
                .as_str()
                .filter(|text| nonempty(text))
                .ok_or_else(|| format!("{path}: meta.{key} must be a non-empty string"))?;
            result.insert(key.into(), text.into());
        }
    }
    Ok(result)
}

pub(crate) fn localized_fields(
    specifier: &str,
    dictionaries: &PluginDictionaries,
    manifest: Option<&Map<String, Value>>,
) -> Map<String, Value> {
    let mut output = Map::new();
    for (key, field, last) in crate::package_display_text::fields(specifier) {
        let fallback = manifest
            .and_then(|m| m.get(field))
            .and_then(Value::as_str)
            .filter(|s| nonempty(s));
        if let Some(value) =
            crate::package_display_text::localized_text(key, dictionaries, fallback, last)
        {
            output.insert(key.into(), value);
        }
    }
    output
}

fn display_fields(specifier: &str) -> Result<Map<String, Value>, String> {
    let mut dictionaries = Vec::new();
    if let Some(locales) = CATALOG.locales.get(specifier) {
        for (language, path) in locales {
            dictionaries.push((language.clone(), dictionary(path, &object(path)?)?));
        }
    }
    let manifest = CATALOG
        .packages
        .get(specifier)
        .filter(|p| p.exported_manifest)
        .map(|p| object(&p.manifest))
        .transpose()?;
    Ok(localized_fields(
        specifier,
        &dictionaries,
        manifest.as_ref(),
    ))
}

pub(crate) fn encode_icon(path: &str, label: &str, data: &[u8]) -> Result<String, String> {
    let kind = crate::package_icon_policy::media_type(path)
        .ok_or_else(|| format!("{label}: icon must be SVG, PNG, JPEG, or WebP"))?;
    if data.len() > crate::package_icon_policy::MAX_BYTES {
        return Err(format!("{label}: icon exceeds 256 KiB"));
    }
    Ok(format!("data:{kind};base64,{}", STANDARD.encode(data)))
}

pub(crate) fn diagnostic(specifier: &str, error: &str) -> String {
    format!("Plugin metadata for {specifier}: Error: {error}")
}

pub fn profile_plugin_meta(specifier: &str, profile: &std::path::Path) -> Option<Value> {
    crate::local_package_metadata::plugin_meta(specifier, profile)
}

/// Display metadata for a shipped package or exported plugin subpath.
pub fn plugin_meta(specifier: &str) -> Option<Value> {
    let mut fields = match display_fields(specifier) {
        Ok(fields) => fields,
        Err(error) => return Some(json!({"error":diagnostic(specifier, &error)})),
    };
    if let Some(path) = CATALOG.icons.get(specifier) {
        match bytes(path).and_then(|data| encode_icon(path, path, data)) {
            Ok(uri) => fields.insert("icon".into(), uri.into()),
            Err(e) => fields.insert("error".into(), diagnostic(specifier, &e).into()),
        };
    }
    (!fields.is_empty()).then_some(Value::Object(fields))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_desktop_release_checks_both_archive_components() {
        validate_desktop_release().unwrap();
        let mut data = DATA.to_vec();
        data[0] ^= 1;
        assert!(check_archive(INDEX.as_bytes(), &data).is_err());
        let truncated = &INDEX.as_bytes()[1..];
        assert!(check_archive(truncated, DATA).is_err());
    }
    #[test]
    fn metadata_respects_subpath_exports_and_manifest_fallback() {
        let startup = plugin_meta("@deepseek-ai/dsh-web-app/startup").unwrap();
        assert_eq!(startup["title"]["en"], "web-app/startup");
        assert!(startup.get("description").is_none());
        assert!(plugin_meta("../package.json").is_none());
        assert!(plugin_meta("@deepseek-ai/dsh-base").unwrap()["description"].is_string());
    }
}
