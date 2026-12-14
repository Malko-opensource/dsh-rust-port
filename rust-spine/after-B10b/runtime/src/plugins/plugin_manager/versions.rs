//! packages/boot/plugin-manager/src/versions.ts: `pnpm view` answers about a
//! package's published versions, and the node-semver operations the manager
//! uses (`valid`, `gt`, `rcompare`, `prerelease`).
use serde_json::{json, Map, Value};
use std::cmp::Ordering;

pub const VERSION_LIST_FIELDS: [&str; 3] = ["versions", "time", "dist-tags"];
pub const VERSION_FIELDS: [&str; 6] = ["name", "version", "engines", "peerDependencies", "deprecated", "dsh"];

/// A parsed SemVer (node-semver `SemVer`, strict).
#[derive(Clone, Debug)]
pub struct SemVer {
    core: [u64; 3],
    pre: Vec<String>,
}

/// node-semver `parse` (non-loose): `None` for an invalid version.
pub fn parse(raw: &str) -> Option<SemVer> {
    if crate::npm_semver::Version::parse(raw).is_none() {
        return None;
    }
    // Valid per the shared FULL grammar; read its parts.
    let text = raw.trim_matches(crate::npm_semver::whitespace);
    let text = text.strip_prefix('v').unwrap_or(text);
    let text = text.split('+').next().unwrap_or(text);
    let (main, pre) = match text.split_once('-') {
        Some((main, pre)) => (main, pre.split('.').map(str::to_owned).collect()),
        None => (text, Vec::new()),
    };
    let mut core = [0u64; 3];
    for (slot, part) in core.iter_mut().zip(main.split('.')) {
        *slot = part.parse().ok()?;
    }
    Some(SemVer { core, pre })
}

impl SemVer {
    /// `semver.version`, the normalized string `valid` returns.
    pub fn version(&self) -> String {
        let main = format!("{}.{}.{}", self.core[0], self.core[1], self.core[2]);
        if self.pre.is_empty() {
            main
        } else {
            format!("{main}-{}", self.pre.join("."))
        }
    }
    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
    /// node-semver `compare` (`compareMain`, then `comparePre`).
    pub fn compare(&self, other: &Self) -> Ordering {
        self.core.cmp(&other.core).then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for i in 0.. {
                    match (self.pre.get(i), other.pre.get(i)) {
                        (None, None) => return Ordering::Equal,
                        (None, Some(_)) => return Ordering::Less,
                        (Some(_), None) => return Ordering::Greater,
                        (Some(a), Some(b)) if a == b => continue,
                        (Some(a), Some(b)) => return compare_identifiers(a, b),
                    }
                }
                Ordering::Equal
            }
        })
    }
}

fn compare_identifiers(a: &str, b: &str) -> Ordering {
    let numeric = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    match (numeric(a), numeric(b)) {
        (true, true) => a.parse::<f64>().unwrap_or(0.0).total_cmp(&b.parse::<f64>().unwrap_or(0.0)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

/// `semver.valid(text)`.
pub fn valid(text: &str) -> Option<String> {
    parse(text).map(|v| v.version())
}

/// `semver.gt(a, b)`; both must be valid.
pub fn gt(a: &str, b: &str) -> bool {
    match (parse(a), parse(b)) {
        (Some(a), Some(b)) => a.compare(&b) == Ordering::Greater,
        _ => false,
    }
}

/// One published version newer than the installed one (`PublishedVersion`).
#[derive(Clone, Debug, PartialEq)]
pub struct PublishedVersion {
    pub version: String,
    pub published_at: Option<String>,
    pub tags: Vec<String>,
    pub prerelease: bool,
}

impl PublishedVersion {
    pub fn to_json(&self) -> Map<String, Value> {
        let mut out = Map::new();
        out.insert("version".into(), json!(self.version));
        if let Some(at) = &self.published_at {
            out.insert("publishedAt".into(), json!(at));
        }
        out.insert("tags".into(), json!(self.tags));
        out.insert("prerelease".into(), json!(self.prerelease));
        out
    }
}

fn record_of(value: Option<&Value>) -> Option<&Map<String, Value>> {
    value.and_then(Value::as_object)
}

/// `newerVersions(answer, installed)`.
pub fn newer_versions(answer: &Value, installed: &str) -> Result<Vec<PublishedVersion>, String> {
    let fields = answer.as_object();
    let versions = fields.and_then(|f| f.get("versions"));
    let listed: Vec<Value> = match versions {
        Some(Value::String(one)) => vec![Value::String(one.clone())],
        Some(Value::Array(items)) => items.clone(),
        _ => return Err("pnpm view answered no versions".into()),
    };
    let empty = Map::new();
    let time = record_of(fields.and_then(|f| f.get("time"))).unwrap_or(&empty);
    let tags: Vec<(&String, &Value)> = record_of(fields.and_then(|f| f.get("dist-tags"))).map_or_else(Vec::new, |m| m.iter().collect());
    let mut newer: Vec<(String, SemVer)> = listed
        .iter()
        .filter_map(Value::as_str)
        .filter(|version| valid(version).is_some() && gt(version, installed))
        .map(|version| (version.to_owned(), parse(version).expect("valid")))
        .collect();
    // `sort(semver.rcompare)`, stable.
    newer.sort_by(|a, b| b.1.compare(&a.1));
    Ok(newer
        .into_iter()
        .map(|(version, parsed)| PublishedVersion {
            published_at: time.get(&version).and_then(Value::as_str).map(str::to_owned),
            tags: tags.iter().filter(|(_, tagged)| tagged.as_str() == Some(&version)).map(|(tag, _)| (*tag).clone()).collect(),
            prerelease: parsed.is_prerelease(),
            version,
        })
        .collect())
}

/// What one version's manifest says (`VersionFacts`); `manifest` keeps the
/// fields compatibility reads, in the original's order.
#[derive(Clone, Debug, PartialEq)]
pub struct VersionFacts {
    pub manifest: Value,
    pub bundle: bool,
    pub deprecated: Option<String>,
}

/// `versionFacts(answer, name, version)`.
pub fn version_facts(answer: &Value, name: &str, version: &str) -> VersionFacts {
    let empty = Map::new();
    let fields = answer.as_object().unwrap_or(&empty);
    let mut manifest = Map::new();
    manifest.insert("name".into(), json!(fields.get("name").and_then(Value::as_str).unwrap_or(name)));
    manifest.insert("version".into(), json!(fields.get("version").and_then(Value::as_str).unwrap_or(version)));
    for key in ["engines", "peerDependencies"] {
        if let Some(value) = fields.get(key) {
            manifest.insert(key.into(), value.clone());
        }
    }
    let bundle = record_of(fields.get("dsh")).and_then(|dsh| record_of(dsh.get("bundle"))).is_some();
    let deprecated = fields.get("deprecated").and_then(Value::as_str).filter(|d| !d.is_empty()).map(str::to_owned);
    VersionFacts { manifest: Value::Object(manifest), bundle, deprecated }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_versions_manifest_keeping_the_asked_identity() {
        let bundle = json!({"bundle": {"patch": "./p.yml"}});
        assert_eq!(
            version_facts(
                &json!({"name": "x", "version": "1.0.0", "engines": {"dsh": ">=1"}, "peerDependencies": {"a": "1"}, "deprecated": "old", "dsh": bundle}),
                "y",
                "2.0.0"
            ),
            VersionFacts {
                manifest: json!({"name": "x", "version": "1.0.0", "engines": {"dsh": ">=1"}, "peerDependencies": {"a": "1"}}),
                bundle: true,
                deprecated: Some("old".into())
            }
        );
        let plain = VersionFacts { manifest: json!({"name": "y", "version": "2.0.0"}), bundle: false, deprecated: None };
        assert_eq!(version_facts(&json!({"dsh": {"bundle": "no"}, "deprecated": ""}), "y", "2.0.0"), plain);
        assert_eq!(version_facts(&json!("scalar"), "y", "2.0.0"), plain);
    }

    #[test]
    fn orders_newer_versions_newest_first() {
        let newer = newer_versions(&json!({"versions": ["1.0.0", "1.10.0", "1.2.0", 7], "time": "x", "dist-tags": []}), "1.0.0").unwrap();
        assert_eq!(
            newer,
            vec![
                PublishedVersion { version: "1.10.0".into(), published_at: None, tags: vec![], prerelease: false },
                PublishedVersion { version: "1.2.0".into(), published_at: None, tags: vec![], prerelease: false },
            ]
        );
        assert_eq!(newer_versions(&Value::Null, "1.0.0").unwrap_err(), "pnpm view answered no versions");
    }

    #[test]
    fn reads_times_tags_prereleases_and_a_single_version_string() {
        let answer = json!({
            "versions": ["1.0.0", "2.0.0-beta.2", "2.0.0-beta.10", "2.0.0"],
            "time": {"2.0.0": "2026-01-01T00:00:00.000Z"},
            "dist-tags": {"latest": "2.0.0", "next": "2.0.0-beta.10"}
        });
        let newer = newer_versions(&answer, "1.0.0").unwrap();
        let order: Vec<&str> = newer.iter().map(|v| v.version.as_str()).collect();
        assert_eq!(order, ["2.0.0", "2.0.0-beta.10", "2.0.0-beta.2"]);
        assert_eq!(newer[0].published_at.as_deref(), Some("2026-01-01T00:00:00.000Z"));
        assert_eq!(newer[0].tags, ["latest"]);
        assert!(newer[1].prerelease && newer[1].tags == ["next"]);
        assert_eq!(newer_versions(&json!({"versions": "3.0.0"}), "1.0.0").unwrap()[0].version, "3.0.0");
        assert!(gt("1.0.1", "1.0.0") && !gt("1.0.0", "1.0.0") && !gt("1.0.0-rc.1", "1.0.0"));
        assert_eq!(valid("v1.2.3"), Some("1.2.3".into()));
        assert_eq!(valid("1.2"), None);
    }
}
