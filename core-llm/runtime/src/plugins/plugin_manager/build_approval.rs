//! packages/boot/plugin-manager/src/build-approval.ts: pnpm's pending
//! dependency scripts in the profile's `pnpm-workspace.yaml` (`allowBuilds`).
//! Edits keep the file's comments (`yaml_edit`); a file that does not exist
//! yet is written the way the `yaml` package prints a `{}` document it
//! added the mapping to.
use super::failure::Failure;
use super::yaml_nodes::{self, scalar_text, Node};
use regex::Regex;
use std::path::Path;
use std::str::FromStr;
use std::sync::LazyLock;

/// Value pnpm leaves for a build script that still needs a decision.
pub const UNDECIDED_BUILD: &str = "set this to true or false";

static IGNORED_BUILDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)Ignored build scripts: ([^\n\r\u{2028}\u{2029}]+)").unwrap());
static GIT_DEP_PREPARE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?mR)ERR_PNPM_GIT_DEP_PREPARE_NOT_ALLOWED[\s\S]*?^allowBuilds:\r?\n[ \t]+([^\n\r\u{2028}\u{2029}]+?): true$").unwrap()
});

/// Whether an `allowBuilds` key names a git URL carrying a credential.
fn carries_credential(key: &str) -> bool {
    let Some(at) = key.find("@git+") else { return false };
    let rest = &key[at + "@git+".len()..];
    let rest = rest.split('#').next().unwrap_or(rest);
    let Ok(url) = url::Url::parse(rest) else { return false };
    url.password().is_some_and(|p| !p.is_empty())
        || (!url.username().is_empty() && matches!(url.scheme(), "http" | "https"))
}

struct Policy {
    text: String,
    existed: bool,
    pending: Vec<String>,
    keys: Vec<String>,
}

fn read_policy(dir: &Path) -> Result<Policy, Failure> {
    let path = dir.join("pnpm-workspace.yaml");
    let (text, existed) = match std::fs::read_to_string(&path) {
        Ok(text) => (text, true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => ("{}\n".to_owned(), false),
        Err(error) => return Err(Failure::Other(super::io_message(&error, "open", &path))),
    };
    let root = yaml_nodes::parse(&text).map_err(Failure::Other)?;
    let Some(root @ Node::Map { .. }) = root else {
        return Err("pnpm-workspace.yaml must be a YAML mapping".into());
    };
    let builds = root.get("allowBuilds");
    let mut keys = Vec::new();
    let mut pending = Vec::new();
    if let Some(builds) = builds {
        let Node::Map { pairs, .. } = builds else { return Err("allowBuilds must be a YAML mapping".into()) };
        if builds.has_anchor_or_alias() {
            return Err("allowBuilds must not contain YAML anchors or aliases".into());
        }
        for (key, value) in pairs {
            let Some(key) = key.as_str() else { continue };
            keys.push(key.to_owned());
            if !key.contains(['*', '?']) && value.as_str() == Some(UNDECIDED_BUILD) {
                pending.push(key.to_owned());
            }
        }
    }
    Ok(Policy { text, existed, pending, keys })
}

/// One `allowBuilds` value to write.
#[derive(Clone, Copy)]
enum Decision {
    Undecided,
    Allowed,
}

fn write_policy(dir: &Path, policy: &Policy, names: &[String], decision: Decision) -> Result<(), Failure> {
    let value_text = |decision| match decision {
        Decision::Undecided => UNDECIDED_BUILD.to_owned(),
        Decision::Allowed => "true".to_owned(),
    };
    let text = if let Some(pairs) = flow_pairs(policy) {
        // A flow document (`{}` when the file is missing) prints as one flow mapping.
        let mut pairs = pairs;
        for name in names {
            let entry = (scalar_text(name), value_text(decision));
            match pairs.iter_mut().find(|(key, _)| *key == entry.0) {
                Some(existing) => *existing = entry,
                None => pairs.push(entry),
            }
        }
        let pairs: Vec<String> = pairs.into_iter().map(|(key, value)| format!("{key}: {value}")).collect();
        format!("{{ allowBuilds: {{ {} }} }}\n", pairs.join(", "))
    } else {
        let document = yaml_edit::Document::from_str(&policy.text).map_err(|e| Failure::Other(e.to_string()))?;
        let root = document.as_mapping().ok_or("pnpm-workspace.yaml must be a YAML mapping")?;
        let builds = match root.get_mapping("allowBuilds") {
            Some(builds) => builds,
            None => {
                root.set("allowBuilds", yaml_edit::Mapping::new());
                root.get_mapping("allowBuilds").ok_or("allowBuilds must be a YAML mapping")?
            }
        };
        for name in names {
            match decision {
                Decision::Undecided => builds.set(name.as_str(), UNDECIDED_BUILD),
                Decision::Allowed => builds.set(name.as_str(), true),
            };
        }
        let mut text = document.to_string();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text
    };
    let path = dir.join("pnpm-workspace.yaml");
    crate::atomic_write::write_file_atomic(&path, text.as_bytes(), 0o600, None)
        .map_err(|error| Failure::Other(super::io_message(&error, "open", &path)))
}

/// The `allowBuilds` pairs of a flow document holding nothing else, as
/// printed key and value text; `None` for any other document.
fn flow_pairs(policy: &Policy) -> Option<Vec<(String, String)>> {
    if !policy.existed {
        return Some(Vec::new());
    }
    if !policy.text.trim_start().starts_with('{') {
        return None;
    }
    let Ok(Some(Node::Map { pairs, .. })) = yaml_nodes::parse(&policy.text) else { return None };
    match pairs.as_slice() {
        [] => Some(Vec::new()),
        [(key, Node::Map { pairs: builds, .. })] if key.as_str() == Some("allowBuilds") => builds
            .iter()
            .map(|(key, value)| match (key, value) {
                (Node::Scalar { value: k, plain: kp, .. }, Node::Scalar { value: v, plain: vp, .. }) => Some((
                    if *kp { k.clone() } else { scalar_text(k) },
                    if *vp { v.clone() } else { scalar_text(v) },
                )),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// `blockedBuildNames(output)`.
pub fn blocked_build_names(output: &str) -> Vec<String> {
    let ignored: Vec<&str> = IGNORED_BUILDS.captures(output).map_or_else(Vec::new, |caps| caps.get(1).unwrap().as_str().split(',').collect());
    let git = GIT_DEP_PREPARE.captures(output).map(|caps| caps.get(1).unwrap().as_str());
    ignored
        .into_iter()
        .chain(git)
        .map(|name| super::install_spec::js_trim(name).to_owned())
        .filter(|name| !name.is_empty() && !name.contains(['*', '?']) && !carries_credential(name))
        .collect()
}

/// `recordPendingBuilds(dir, output)`.
pub fn record_pending_builds(dir: &Path, output: &str) -> Result<Vec<String>, Failure> {
    let policy = read_policy(dir)?;
    let added: Vec<String> = blocked_build_names(output).into_iter().filter(|name| !policy.keys.contains(name)).collect();
    if added.is_empty() {
        return Ok(policy.pending);
    }
    write_policy(dir, &policy, &added, Decision::Undecided)?;
    Ok(policy.pending.into_iter().chain(added).collect())
}

/// `approveBuilds(dir, names)`.
pub fn approve_builds(dir: &Path, names: &[String]) -> Result<(), Failure> {
    let policy = read_policy(dir)?;
    if names.iter().any(|name| !policy.pending.contains(name)) {
        return Err(Failure::management("stale-approval"));
    }
    if names.is_empty() {
        return Ok(());
    }
    write_policy(dir, &policy, names, Decision::Allowed)
}

#[cfg(test)]
mod tests;
