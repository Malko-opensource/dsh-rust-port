use super::contract;
use crate::{
    atomic_write::{mkdir, with_file_lock, write_file_atomic, LockOptions},
    launch_environment::{Snapshot, Source},
};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    str::FromStr,
    sync::Mutex,
    time::Duration,
};
use tokio::sync::broadcast;
use yaml_edit::Document;

const FAILED: &str = "desktop welcome: Web RPC failed";
type Result<T> = std::result::Result<T, String>;

pub(crate) fn valid_ref(s: &str) -> bool {
    let mut b = s.bytes();
    b.next()
        .is_some_and(|x| x.is_ascii_alphabetic() || x == b'_')
        && b.all(|x| x.is_ascii_alphanumeric() || x == b'_')
}
pub(crate) fn inherited_api_key(reference: &str, environment: &Snapshot) -> Option<String> {
    environment.get_from(reference, &[Source::Process]).filter(|entry| !entry.value.is_empty())
        .or_else(|| environment.get_from(reference, &[Source::Project, Source::User]).filter(|entry| !entry.value.is_empty()))
        .map(|entry| entry.value.to_owned())
}

fn segment(s: &str) -> bool {
    let mut b = s.bytes();
    b.next().is_some_and(|x| x.is_ascii_lowercase())
        && b.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == b'-')
}
fn mapping(v: Option<&Value>) -> Result<Option<&Map<String, Value>>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(m)) => Ok(Some(m)),
        _ => Err(FAILED.into()),
    }
}
fn get_text(path: &Path) -> Result<Option<String>> {
    match fs::metadata(path) {
        Ok(metadata) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if metadata.permissions().mode() & 0o077 != 0 {
                    return Err(FAILED.into());
                }
            }
            #[cfg(not(unix))]
            let _ = metadata;
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // Node's canonicalizeWatchPath checks that the nearest existing ancestor
            // of a missing suffix is an enumerable directory (also on Windows).
            for ancestor in path.ancestors().skip(1) {
                match fs::canonicalize(ancestor) {
                    Ok(canonical) => {
                        fs::read_dir(canonical).map_err(|_| FAILED)?;
                        return Ok(None);
                    }
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(_) => return Err(FAILED.into()),
                }
            }
            return Err(FAILED.into());
        }
        Err(_) => return Err(FAILED.into()),
    }
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(FAILED.into()),
    }
}
fn document(text: Option<&str>) -> Result<Value> {
    let source = text.unwrap_or("").trim_start_matches('\u{feff}');
    if source
        .lines()
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
    {
        return Ok(Value::Object(Map::new()));
    }
    let value = crate::profile_yaml::document(source).map_err(|_| FAILED)?;
    if value.is_null() {
        return Ok(Value::Object(Map::new()));
    }
    if !value.is_object() {
        return Err(FAILED.into());
    }
    Ok(value)
}
// Zod 4.6.6 z.url() admits a URL with its ECMAScript outer whitespace
// trimmed, then removes ASCII tab/CR/LF from the returned spelling.
fn grant_issuer(input: &str) -> Option<[u8; 32]> {
    let units = input.encode_utf16().collect::<Vec<_>>();
    let trimmed = String::from_utf16(crate::js_text::trim(&units)).ok()?;
    url::Url::parse(&trimmed).ok()?;
    let value = trimmed.replace(['\t', '\r', '\n'], "");
    Some(Sha256::digest(value.as_bytes()).into())
}
#[derive(Default)]
struct Facts {
    refs: HashMap<String, String>,
    issuer: Option<[u8; 32]>,
    account: Option<bool>, // None means absent. Some(false) is an invalid account grant.
}
impl Facts {
    fn from_value(value: &Value) -> Result<Self> {
        let map = value.as_object().ok_or(FAILED)?;
        if !map.is_empty()
            && map.get("version").and_then(Value::as_f64) != Some(contract::VERSION as f64)
        {
            return Err(FAILED.into());
        }
        let mut out = Self::default();
        for (key, v) in mapping(map.get("refs"))?.into_iter().flatten() {
            if !valid_ref(key) || !v.as_str().is_some_and(|s| !s.is_empty()) {
                return Err(FAILED.into());
            }
            out.refs.insert(key.clone(), v.as_str().expect("validated credential").to_owned());
        }
        for (key, v) in mapping(map.get("records"))?.into_iter().flatten() {
            if !key
                .split_once('/')
                .is_some_and(|(a, b)| segment(a) && segment(b))
            {
                return Err(FAILED.into());
            }
            let fields = v.as_object().ok_or(FAILED)?;
            let grant = match fields.get("kind").and_then(Value::as_str) {
                Some("api-key") => {
                    if fields
                        .keys()
                        .any(|k| !matches!(k.as_str(), "kind" | "key" | "env"))
                    {
                        return Err(FAILED.into());
                    }
                    if fields
                        .get("key")
                        .is_some_and(|v| !v.as_str().is_some_and(|s| !s.is_empty()))
                    {
                        return Err(FAILED.into());
                    }
                    if let Some(env) = fields.get("env") {
                        for (k, v) in env.as_object().ok_or(FAILED)? {
                            if !valid_ref(k) || !v.as_str().is_some_and(|s| !s.is_empty()) {
                                return Err(FAILED.into());
                            }
                        }
                    }
                    false
                }
                Some("grant") => {
                    if fields.len() != 2 || !fields.contains_key("payload") {
                        return Err(FAILED.into());
                    }
                    let grant = &fields["payload"];
                    grant["version"].as_f64() == Some(1.0)
                        && grant["token"].as_str().is_some_and(|s| !s.is_empty())
                        && grant["issuer"].as_str().and_then(grant_issuer).is_some()
                }
                _ => return Err(FAILED.into()),
            };
            if key == contract::ACCOUNT_KEY {
                out.account = Some(grant);
                if grant {
                    out.issuer = fields["payload"]["issuer"].as_str().and_then(grant_issuer);
                }
            }
        }
        Ok(out)
    }
}

fn flat(text: &str, parsed: &Value) -> Option<String> {
    let entries = parsed.as_object()?;
    if entries.is_empty()
        || entries.contains_key("version")
        || text
            .lines()
            .any(|s| s.starts_with('%') || s.starts_with("---") || s.starts_with("..."))
    {
        return None;
    }
    if entries
        .iter()
        .any(|(k, v)| !valid_ref(k) || !v.as_str().is_some_and(|s| !s.is_empty()))
    {
        return None;
    }
    // The original recognizer only admits scalar key/value pairs. A resolved YAML alias is not a scalar node.
    let doc = Document::from_str(text).ok()?;
    let map = doc.as_mapping()?;
    if entries.keys().any(|key| {
        map.get(key.as_str())
            .and_then(|n| n.as_scalar().cloned())
            .is_none()
    }) {
        return None;
    }
    let body = text
        .split('\n')
        .map(|s| {
            if s.is_empty() {
                String::new()
            } else {
                format!("  {s}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(format!(
        "version: {}\nrefs:\n{body}{}",
        contract::VERSION,
        if text.ends_with('\n') { "" } else { "\n" }
    ))
}

fn write_locked<T>(path: &Path, f: impl FnOnce() -> Result<T>) -> Result<T> {
    with_file_lock(
        path,
        LockOptions {
            wait: Some(Duration::from_millis(contract::WAIT_MS as u64)),
            signal: None,
        },
        f,
    )
    .map_err(|_| FAILED.into())
}

pub(crate) struct Store {
    path: PathBuf,
    watch: bool,
    facts: Mutex<Facts>,
    account_changes: broadcast::Sender<Option<bool>>,
}
impl Store {
    pub(crate) fn mount(raw: &Value, home: &Path) -> Result<Self> {
        let config = crate::plugin_config::resolve(
            "packages/credentials/credentials-local/src/index.ts",
            "LocalCredentialProvider.Config",
            Some(raw),
        )
        .map_err(|_| FAILED)?
        .ok_or(FAILED)?;
        // The Electron Host process runs with its cwd set to the desktop project.
        let cwd = crate::desktop_ownership::DesktopPaths::from_home(home).profile;
        let path = if let Some(path) = config["path"].as_str() {
            crate::profile_preflight::absolute(&cwd, path)
        } else if let Some(root) = config["dshHome"].as_str() {
            let base = if root == "~" || root.starts_with("~/") || root.starts_with("~\\") {
                crate::home_paths::resolve_home(
                    &std::env::home_dir().ok_or(FAILED)?,
                    Some(Path::new(root)),
                    None,
                )
            } else {
                crate::profile_preflight::absolute(&cwd, root)
            }
            .map_err(|_| FAILED)?;
            Ok(base.join(contract::FILENAME))
        } else {
            Ok(home.join(contract::FILENAME))
        }
        .map_err(|_| FAILED)?;
        let mut text = get_text(&path)?;
        let mut raw = document(text.as_deref())?;
        if text
            .as_deref()
            .is_some_and(|text| flat(text, &raw).is_some())
        {
            text = write_locked(&path, || {
                let current = get_text(&path)?.ok_or(FAILED)?;
                if let Some(next) = flat(&current, &document(Some(&current))?) {
                    Facts::from_value(&document(Some(&next))?)?;
                    write_file_atomic(&path, next.as_bytes(), 0o600, Some(0o700))
                        .map_err(|_| FAILED)?;
                    Ok(Some(next))
                } else {
                    Ok(Some(current))
                }
            })?;
            raw = document(text.as_deref())?;
        }
        Ok(Self {
            path,
            watch: config["watch"].as_bool().unwrap_or(true),
            facts: Mutex::new(Facts::from_value(&raw)?),
            account_changes: broadcast::channel(32).0,
        })
    }
    fn replace_observed(&self, current: &mut Facts, next: Facts) {
        let changed = current.account != next.account;
        *current = next;
        if changed {
            let _ = self.account_changes.send(current.account);
        }
    }

    fn observe<T>(&self, read: impl FnOnce(&Facts) -> Result<T>) -> Result<T> {
        let mut current = self.facts.lock().map_err(|_| FAILED)?;
        if self.watch {
            if let Ok(new) = get_text(&self.path)
                .and_then(|s| document(s.as_deref()))
                .and_then(|v| Facts::from_value(&v))
            {
                self.replace_observed(&mut current, new);
            }
        }
        read(&current)
    }
    pub(crate) fn resolve_api_key(&self, reference: &str, environment: &Snapshot) -> Result<Option<String>> {
        if !valid_ref(reference) {
            return Err(FAILED.into());
        }
        self.observe(|state| {
            Ok(state.refs.get(reference).cloned().or_else(|| inherited_api_key(reference, environment)))
        })
    }

    pub(super) fn describe(
        &self,
        refs: &[String],
        environment: &Snapshot,
    ) -> Result<Vec<(String, bool)>> {
        if refs.len() > contract::BATCH || refs.iter().any(|r| !valid_ref(r)) {
            return Err(FAILED.into());
        }
        self.observe(|state| {
            Ok(refs
                .iter()
                .map(|name| {
                    let present = state.refs.contains_key(name)
                        || environment
                            .get_from(name, &[Source::Process])
                            .is_some_and(|e| !e.value.is_empty())
                        || environment
                            .get_from(name, &[Source::Project, Source::User])
                            .is_some_and(|e| !e.value.is_empty());
                    (name.clone(), present)
                })
                .collect())
        })
    }
    pub(super) fn account_stored(&self) -> Result<bool> {
        self.observe(|s| Self::stored(s.account))
    }

    fn stored(account: Option<bool>) -> Result<bool> {
        match account {
            None => Ok(false),
            Some(true) => Ok(true),
            Some(false) => Err(FAILED.into()),
        }
    }

    pub(super) fn watch_account(&self) -> Result<(bool, broadcast::Receiver<Option<bool>>)> {
        // The opening state and subscription must be taken under the same facts lock.
        self.observe(|state| {
            Ok((Self::stored(state.account)?, self.account_changes.subscribe()))
        })
    }
    /// Account Service.init checks a previously stored grant before first-window reads.
    /// A matching replacement published by another process while acquiring the lock belongs to the active issuer.
    pub(super) fn init_account(&self, origin: &str) -> Result<()> {
        let expected_issuer: [u8; 32] = Sha256::digest(origin.as_bytes()).into();
        let mut current = self.facts.lock().map_err(|_| FAILED)?;
        match current.account {
            Some(false) => return Err(FAILED.into()),
            None => return Ok(()),
            Some(true) if current.issuer == Some(expected_issuer) => return Ok(()),
            _ => (),
        }
        write_locked(&self.path, || {
            let text = get_text(&self.path)?;
            let mut expected = document(text.as_deref())?;
            let fresh = Facts::from_value(&expected)?;
            match fresh.account {
                Some(false) => return Err(FAILED.into()),
                None => {
                    *current = fresh;
                    return Ok(());
                }
                Some(true) if fresh.issuer == Some(expected_issuer) => {
                    *current = fresh;
                    return Ok(());
                }
                _ => (),
            }
            expected["records"]
                .as_object_mut()
                .ok_or(FAILED)?
                .remove(contract::ACCOUNT_KEY);
            let original = text.as_deref().ok_or(FAILED)?;
            let doc = Document::from_str(original).map_err(|_| FAILED)?;
            let root = doc.as_mapping().ok_or(FAILED)?;
            let records = root.get_mapping("records").ok_or(FAILED)?;
            records.remove(contract::ACCOUNT_KEY).ok_or(FAILED)?;
            if records.is_empty() {
                root.set("records", yaml_edit::Mapping::new_flow());
            }
            let next = doc.to_string();
            let actual = document(Some(&next))?;
            if actual != expected {
                return Err(FAILED.into());
            }
            let facts = Facts::from_value(&actual)?;
            write_file_atomic(&self.path, next.as_bytes(), 0o600, Some(0o700))
                .map_err(|_| FAILED)?;
            *current = facts;
            Ok(())
        })
    }
    pub(super) fn save(
        &self,
        reference: &str,
        value: &str,
        still_selected: impl FnOnce() -> bool,
    ) -> Result<()> {
        if !valid_ref(reference) {
            return Err(FAILED.into());
        }
        let mut current = self.facts.lock().map_err(|_| FAILED)?;
        mkdir(self.path.parent().ok_or(FAILED)?, Some(0o700)).map_err(|_| FAILED)?;
        write_locked(&self.path, || {
            let text = get_text(&self.path)?;
            let mut expected = document(text.as_deref())?;
            Facts::from_value(&expected)?;
            expected["version"] = contract::VERSION.into();
            if expected.get("refs").is_some_and(Value::is_null) {
                return Err(FAILED.into());
            }
            let refs = &mut expected["refs"];
            if refs.is_null() {
                *refs = Value::Object(Map::new());
            }
            refs[reference] = Value::String(value.into());
            let original = text.as_deref().unwrap_or("");
            let empty = original
                .lines()
                .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'));
            let base = if empty {
                format!(
                    "{original}{}version: {}\n",
                    if original.is_empty() || original.ends_with('\n') {
                        ""
                    } else {
                        "\n"
                    },
                    contract::VERSION
                )
            } else {
                original.to_owned()
            };
            let doc = Document::from_str(&base).map_err(|_| FAILED)?;
            let root = doc.as_mapping().ok_or(FAILED)?;
            root.set("version", contract::VERSION as i64);
            let leaf = Document::from_str(&format!(
                "[{}]",
                serde_json::to_string(value).map_err(|_| FAILED)?
            ))
            .map_err(|_| FAILED)?
            .as_sequence()
            .and_then(|s| s.get(0))
            .ok_or(FAILED)?;
            if let Some(map) = root.get_mapping("refs") {
                map.set(reference, leaf);
            } else {
                let map = yaml_edit::Mapping::new();
                map.set(reference, leaf);
                root.set("refs", map);
            }
            let next = doc.to_string();
            let actual = document(Some(&next))?;
            if actual != expected {
                return Err(FAILED.into());
            }
            let facts = Facts::from_value(&actual)?;
            if !still_selected() {
                return Err(FAILED.into());
            }
            write_file_atomic(&self.path, next.as_bytes(), 0o600, Some(0o700))
                .map_err(|_| FAILED)?;
            self.replace_observed(&mut current, facts);
            Ok(())
        })
    }
}
