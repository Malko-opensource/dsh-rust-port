use crate::atomic_write::{with_file_lock, write_file_atomic, LockError, LockOptions};
use crate::npm_semver::{exact, satisfies, whitespace, Version};
use crate::package_resources::{object, CATALOG};
use crate::profile_contracts::{EXEMPTIONS_FILE, PACKAGE_NAME};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::{collections::HashSet, fs, io::ErrorKind, path::Path};

pub type Exemptions = IndexMap<String, Vec<String>>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub name: String,
    pub version: String,
    pub runtime_version: String,
    pub requirements: Map<String, Value>,
    pub exempted: bool,
}

fn checked_version(value: Option<&Value>) -> Result<(&str, Version<'_>), String> {
    value
        .and_then(Value::as_str)
        .and_then(|s| Some((s, Version::parse(s)?)))
        .ok_or_else(|| {
            format!(
                "Invalid dsh runtime version: {}; expected a semantic version",
                value
                    .map(Value::to_string)
                    .unwrap_or_else(|| "undefined".into())
            )
        })
}

pub fn runtime_version() -> Result<String, String> {
    let pkg = CATALOG
        .packages
        .get("@deepseek-ai/dsh-app-boot")
        .ok_or("Missing app-boot package.json")?;
    let fields = object(&pkg.manifest)?;
    Ok(checked_version(fields.get("version"))?.0.to_owned())
}

pub fn evaluate(
    manifest: &Value,
    exemptions: &Exemptions,
    runtime: &Value,
) -> Result<Option<Issue>, String> {
    let (runtime_version, version) = checked_version(Some(runtime))?;
    let fields = manifest
        .as_object()
        .ok_or("Plugin manifest must be an object")?;
    let engines = fields
        .get("engines")
        .map(|v| {
            v.as_object()
                .ok_or("Plugin manifest engines must be an object")
        })
        .transpose()?;
    let mut requirements = Map::new();
    if let Some(range) = engines.and_then(|e| e.get("dsh")) {
        if !satisfies(
            &version,
            range
                .as_str()
                .ok_or("Plugin manifest engines.dsh must be a string")?,
        ) {
            requirements.insert("engines.dsh".into(), range.clone());
        }
    } else if let Some(peers) = fields.get("peerDependencies") {
        let peers = peers
            .as_object()
            .ok_or("Plugin manifest peerDependencies must be an object")?;
        for (name, value) in peers {
            let range = value.as_str().ok_or_else(|| {
                format!(
                    "Plugin manifest peerDependencies[{}] must be a string",
                    Value::from(name.as_str())
                )
            })?;
            if name != "@deepseek-ai/dsh" && !name.starts_with("@deepseek-ai/dsh-") {
                continue;
            }
            let effective = match range {
                "workspace:^" | "workspace:~" | "workspace:*" => runtime_version,
                _ => range,
            };
            if !satisfies(&version, effective) {
                requirements.insert(name.to_owned(), value.clone());
            }
        }
    }
    if requirements.is_empty() {
        return Ok(None);
    }
    let identity = |field: &str| {
        fields.get(field).and_then(Value::as_str).filter(|s| !s.trim_matches(whitespace).is_empty())
        .map(str::to_owned).ok_or_else(||format!("Plugin manifest {field} must be a non-empty string when dsh requirements are unmet"))
    };
    let name = identity("name")?;
    let plugin_version = identity("version")?;
    let exempted = exemptions
        .get(&format!("{name}@{plugin_version}"))
        .is_some_and(|versions| versions.iter().any(|v| v == runtime_version));
    Ok(Some(Issue {
        name,
        version: plugin_version,
        runtime_version: runtime_version.into(),
        requirements,
        exempted,
    }))
}

pub fn warning(issue: &Issue) -> String {
    crate::profile_contracts::compatibility_warning(issue)
}

pub struct ProfileCompatibility {
    pub exemptions: Exemptions,
    pub warnings: Vec<String>,
    pub rewritable: bool,
}
// Property names and rejected values may contain lone UTF-16 surrogates. Decode
// individual entries so a rejected record never discards a valid sibling.
#[derive(Eq, PartialEq, Hash)]
struct JsonKey(Vec<u16>);

impl<'de> Deserialize<'de> for JsonKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let token = <&RawValue>::deserialize(deserializer)?;
        crate::js_text::from_json(token)
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}
impl JsonKey {
    fn enumeration_rank(&self) -> u32 {
        // ECMA OwnPropertyKeys puts array indices before strings, in numeric order.
        let Ok(text) = String::from_utf16(&self.0) else {
            return u32::MAX;
        };
        text.parse::<u32>()
            .ok()
            .filter(|n| n.to_string() == text)
            .unwrap_or(u32::MAX)
    }
}
/// Bundle selection consumes only grants. Row admission reads the file again
/// after composing the profile and reports diagnostics from that later read.
pub(crate) fn bundle_exemptions(dir: &Path, bundles: &[String]) -> Exemptions {
    if bundles.is_empty() {
        Exemptions::new()
    } else {
        read_profile(dir).exemptions
    }
}

pub fn read_profile(dir: &Path) -> ProfileCompatibility {
    let file = dir.join(EXEMPTIONS_FILE);
    let path = file.display();
    let mut result = ProfileCompatibility {
        exemptions: Exemptions::new(),
        warnings: Vec::new(),
        rewritable: true,
    };
    let unreadable = |reason: String| ProfileCompatibility {
        exemptions: Exemptions::new(),
        rewritable: false,
        warnings: vec![format!(
            "{path} {reason}; treating the profile as having no exemptions"
        )],
    };
    let data = match fs::read(&file) {
        Ok(data) => data,
        Err(e) if e.kind() == ErrorKind::NotFound => return result,
        Err(e) => return unreadable(format!("cannot be read ({e})")),
    };
    let text = String::from_utf8_lossy(&data);
    let root = match serde_json::from_str::<&RawValue>(&text) {
        Ok(raw) => raw,
        Err(e) => return unreadable(format!("is not valid JSON ({e})")),
    };
    if !root.get().starts_with('{') {
        return unreadable("must map exact package@version keys to DSH version lists".into());
    }
    let mut records = match serde_json::from_str::<IndexMap<JsonKey, &RawValue>>(root.get()) {
        Ok(records) => records,
        Err(e) => return unreadable(format!("is not valid JSON ({e})")),
    };
    records.sort_by_cached_key(|k, _| k.enumeration_rank());
    for (raw, value) in records {
        let Some(key) = String::from_utf16(&raw.0)
            .ok()
            .filter(|k| exact_package_version(k))
        else {
            let label = crate::js_text::to_json(&raw.0).expect("valid JSON property name");
            result.warnings.push(format!(
                "{path}: {} is not an exact package-name@version key; the record is ignored",
                label.get()
            ));
            continue;
        };
        let versions = serde_json::from_str::<Vec<String>>(value.get())
            .ok()
            .filter(|items| items.iter().all(|v| exact(v)));
        match versions {
            Some(versions) => {
                result.exemptions.insert(key, versions);
            }
            None => result.warnings.push(format!(
                "{path}: {key} must contain a list of exact DSH versions; the record is ignored"
            )),
        }
    }
    result.rewritable = result.warnings.is_empty();
    result
}

fn exact_package_version(key: &str) -> bool {
    key.rsplit_once('@')
        .is_some_and(|(name, version)| PACKAGE_NAME.test_str(name) && exact(version))
}

pub fn validate_exemption(package: &str, runtime: &str) -> Result<(), String> {
    if exact_package_version(package) && exact(runtime) {
        return Ok(());
    }
    Err("Version exemptions require an exact npm package-name@version and an exact DSH runtime version".into())
}

#[derive(Debug)]
pub enum ExemptionError {
    Message(String),
    Lock(LockError),
}
impl From<String> for ExemptionError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}
impl From<&str> for ExemptionError {
    fn from(value: &str) -> Self {
        Self::Message(value.to_owned())
    }
}
impl From<LockError> for ExemptionError {
    fn from(value: LockError) -> Self {
        Self::Lock(value)
    }
}
impl std::fmt::Display for ExemptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => f.write_str(message),
            Self::Lock(e) => std::fmt::Display::fmt(e, f),
        }
    }
}
impl std::error::Error for ExemptionError {}
impl ExemptionError {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Lock(LockError::Timeout { .. }) => "FileLockError",
            Self::Lock(LockError::WaitAborted { .. } | LockError::Aborted(_)) => "AbortError",
            _ => "Error",
        }
    }
}
pub fn set_version_exemption(
    dir: &Path,
    package: &str,
    runtime: &str,
    enabled: bool,
    accept_risk: bool,
) -> Result<(), ExemptionError> {
    validate_exemption(package, runtime)?;
    if enabled && !accept_risk {
        return Err("Incompatible plugins may cause crashes or data loss. To grant this exact-version exemption, explicitly acknowledge the risk with --accept-risk (acceptRisk: true).".into());
    }
    let current = runtime_version()?;
    if enabled && runtime != current {
        return Err(format!("Cannot approve DSH {runtime}: this application runs DSH {current}. Use --dsh-version {current}.").into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let file = dir.join(EXEMPTIONS_FILE);
    with_file_lock(&file, LockOptions::default(), || {
        let mut policy = read_profile(dir);
        if !policy.rewritable {
            return Err(format!(
                "{EXEMPTIONS_FILE} must be repaired before exemptions change:\n{}",
                policy.warnings.join("\n")
            )
            .into());
        }
        if enabled {
            let versions = policy.exemptions.entry(package.to_owned()).or_default();
            versions.push(runtime.to_owned());
            let mut seen = HashSet::new();
            versions.retain(|v| seen.insert(v.clone()));
        } else if let Some(versions) = policy.exemptions.get_mut(package) {
            versions.retain(|v| v != runtime);
            if versions.is_empty() {
                policy.exemptions.shift_remove(package);
            }
        }
        let mut bytes = serde_json::to_vec_pretty(&policy.exemptions).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        write_file_atomic(&file, &bytes, 0o600, None)
            .map_err(|e| ExemptionError::Message(format!("{}: {e}", file.display())))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_permissions_keep_valid_siblings_and_cannot_be_overwritten_by_a_grant() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(EXEMPTIONS_FILE);
        let raw=br#"{"ok@1.2.3":["1.0.0"],"bad\ud800":[],"x@1.0.0":["\udfff"],"20":[],"3":[], "ok@1.2.3":["2.0.0"]}"#;
        fs::write(&path, raw).unwrap();
        let p = read_profile(tmp.path());
        assert_eq!(p.exemptions["ok@1.2.3"], ["2.0.0"]);
        assert!(!p.rewritable);
        assert_eq!(p.warnings.len(), 4);
        assert!(
            p.warnings[0].contains("\"3\"")
                && p.warnings[1].contains("\"20\"")
                && p.warnings[2].contains("\\ud800")
        );
        assert!(set_version_exemption(
            tmp.path(),
            "ok@1.2.3",
            &runtime_version().unwrap(),
            true,
            true
        )
        .is_err());
        assert_eq!(fs::read(path).unwrap(), raw);
    }
}
