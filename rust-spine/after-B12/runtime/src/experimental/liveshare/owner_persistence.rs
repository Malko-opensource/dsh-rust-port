//! Port of `src/host/owner-persistence.ts`: the owner state file (the Relay override, the shares
//! this host restores, and the Relay rows it still owes a deletion).
//!
//! Writes go through the crate's atomic writer and are serialized, so the newest content lands
//! last. Strings in the state are held text (`liveshare_protocol::js_string`): the file is read
//! with `js_json::parse` and written with `js_json::stringify_held_pretty`, so a lone unit in a
//! title, session id or subject id is copied through as the original copies it.

use std::path::Path;
use std::sync::Mutex;

use indexmap::IndexMap;
use serde_json::{Map, Value};

use super::base64_url::base64_url;
use super::fork_policy::ViewerSessionMode;
use super::owner_types::{AccessMode, OwnerShare, ViewerPluginAccess};
use super::random::random_bytes;
use super::relay_url::normalize_relay_url;
use crate::experimental::liveshare_protocol::js_json::{self, JsJson};
use crate::experimental::liveshare_protocol::js_string;

/// One Relay row this host stopped but has not deleted there yet (`PendingRelayRemoval`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRelayRemoval {
    pub relay: String,
    pub share_id: String,
    pub gateway_token: String,
}

/// Owner state read from disk (`LoadedOwnerState`).
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedOwnerState {
    pub relay_url: Option<String>,
    pub instance_id: String,
    /// Keyed by share id in file order (a repeated id keeps its first position and last record).
    pub shares: IndexMap<String, OwnerShare>,
    pub pending_removals: IndexMap<String, PendingRelayRemoval>,
}

fn invalid(file: &Path) -> String {
    format!(
        "liveshare-share-host: invalid owner state file {}",
        file.display()
    )
}

/// One owner DSH instance id (`base64Url(randomBytes(9))`).
pub fn new_instance_id() -> String {
    base64_url(&random_bytes(9))
}

/// `loadOwnerState(file)`: read the state file, or an empty state with a fresh instance id when
/// it does not exist. `Err` is the thrown message.
pub fn load_owner_state(file: &Path) -> Result<LoadedOwnerState, String> {
    if !file.exists() {
        return Ok(LoadedOwnerState {
            relay_url: None,
            instance_id: new_instance_id(),
            shares: IndexMap::new(),
            pending_removals: IndexMap::new(),
        });
    }
    let bytes = std::fs::read(file).map_err(|error| error.to_string())?;
    parse_owner_state(&String::from_utf8_lossy(&bytes), file)
}

/// The document half of [`load_owner_state`]; `file` only names the file in messages.
pub fn parse_owner_state(text: &str, file: &Path) -> Result<LoadedOwnerState, String> {
    // `readFileSync(file, 'utf8')` drops no BOM, so a BOM fails `JSON.parse`.
    // Held text, as `JSON.parse` keeps it: titles, session ids and subject ids are copied through.
    let parsed = js_json::parse(text).ok_or_else(|| invalid(file))?;
    let Some(document) = parsed.as_object() else {
        return Err(invalid(file));
    };
    let Some(stored) = document.get("shares").and_then(Value::as_array) else {
        return Err(invalid(file));
    };
    let relay_url = match document.get("relayUrl") {
        None => None,
        Some(value) if js_json::js_str(value).is_some_and(|v| !v.is_empty()) => {
            Some(held_relay_url(js_json::js_str(value).unwrap_or_default())?)
        }
        Some(_) => return Err(invalid(file)),
    };
    let instance_id = match document.get("instanceId") {
        Some(id) if js_json::js_str(id).is_some_and(|id| !id.is_empty()) => {
            js_json::js_str(id).unwrap_or_default().to_owned()
        }
        _ => new_instance_id(),
    };
    let mut shares = IndexMap::new();
    for value in stored {
        let Some(record) = value.as_object().filter(|r| is_persisted_owner_share(r)) else {
            return Err(invalid(file));
        };
        let share = restore_share(record)?;
        shares.insert(share.share_id.clone(), share);
    }
    let mut pending_removals = IndexMap::new();
    if let Some(Value::Array(removals)) = document.get("pendingRemovals") {
        for value in removals {
            let Some(row) = value.as_object().filter(|r| is_pending_relay_removal(r)) else {
                return Err(invalid(file));
            };
            let removal = PendingRelayRemoval {
                relay: held_relay_url(text_of(row, "relay"))?,
                share_id: text_of(row, "shareId").to_owned(),
                gateway_token: text_of(row, "gatewayToken").to_owned(),
            };
            pending_removals.insert(removal.share_id.clone(), removal);
        }
    }
    Ok(LoadedOwnerState {
        relay_url,
        instance_id,
        shares,
        pending_removals,
    })
}

/// `normalizeRelayUrl` over held text: `new URL` reads the JavaScript string (a lone unit as
/// U+FFFD, a literal marker once), so the held form is decoded first. The result is ASCII.
fn held_relay_url(value: &str) -> Result<String, String> {
    normalize_relay_url(&js_string::well_formed(value))
}

fn text_of<'a>(record: &'a Map<String, Value>, key: &str) -> &'a str {
    record
        .get(key)
        .and_then(js_json::js_str)
        .unwrap_or_default()
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| js_json::js_str(v).map(str::to_owned))
        .collect()
}

/// `encodeURIComponent`.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn restore_share(record: &Map<String, Value>) -> Result<OwnerShare, String> {
    let relay = held_relay_url(text_of(record, "relay"))?;
    // `encodeURIComponent` throws on a lone unit (V8's `URIError` message) and encodes the
    // JavaScript text, not its held form.
    let id = text_of(record, "shareId");
    if js_string::has_lone(id) {
        return Err("URI malformed".into());
    }
    let encoded_id = encode_uri_component(&js_string::well_formed(id));
    let share_id = text_of(record, "shareId").to_owned();
    let session_ids = match record.get("sessionIds") {
        Some(list) => strings(list),
        None => vec![text_of(record, "sessionId").to_owned()],
    };
    let access = record.get("access").and_then(Value::as_object).map(|a| {
        let mut access = js_json::deep_clone_map(a);
        let mode = stored_access_mode(a.get("mode").and_then(js_json::js_str).unwrap_or_default());
        access.insert("mode".into(), mode.name().into());
        JsJson::from_held(Value::Object(access))
    });
    let viewer_plugins = record
        .get("viewerPlugins")
        .and_then(Value::as_array)
        .filter(|list| !list.is_empty())
        .map(|list| {
            list.iter()
                .map(|policy| JsJson::from_held(js_json::deep_clone(policy)))
                .collect()
        });
    Ok(OwnerShare {
        link: format!("{relay}/?shareId={encoded_id}"),
        share_id,
        session_ids,
        session_title: text_of(record, "sessionTitle").to_owned(),
        access_mode: stored_access_mode(text_of(record, "accessMode")),
        relay,
        gateway_token: text_of(record, "gatewayToken").to_owned(),
        allowed_subject_ids: strings(&record["allowedSubjectIds"]),
        access,
        revision: 1.0,
        created_at: text_of(record, "createdAt").to_owned(),
        expires_at: record
            .get("expiresAt")
            .and_then(js_json::js_str)
            .map(str::to_owned),
        // A record with no tier reads back as `view`; its own switch decides forking.
        session_mode: if record.get("sessionMode").and_then(js_json::js_str) == Some("write") {
            ViewerSessionMode::Write
        } else {
            ViewerSessionMode::View
        },
        allows_fork: record.get("allowsFork") == Some(&Value::Bool(true)),
        viewer_plugin_access: Some(access_of(record)),
        viewer_plugins,
        reconnect_stopped: None,
        online: false,
    })
}

/// `storedAccessMode`: the retired `approval` spelling reads as `selected`.
pub fn stored_access_mode(mode: &str) -> AccessMode {
    if mode == "open" {
        AccessMode::Open
    } else {
        AccessMode::Selected
    }
}

/// `accessOf`: `all`/`custom` as stated; otherwise nonempty per-plugin policies read as `custom`.
fn access_of(record: &Map<String, Value>) -> ViewerPluginAccess {
    match ViewerPluginAccess::parse(record.get("viewerPluginAccess")) {
        Some(access @ (ViewerPluginAccess::All | ViewerPluginAccess::Custom)) => access,
        _ => {
            let any = record
                .get("viewerPlugins")
                .and_then(Value::as_array)
                .is_some_and(|list| !list.is_empty());
            if any {
                ViewerPluginAccess::Custom
            } else {
                ViewerPluginAccess::None
            }
        }
    }
}

fn nonempty(record: &Map<String, Value>, key: &str) -> bool {
    record
        .get(key)
        .and_then(js_json::js_str)
        .is_some_and(|s| !s.is_empty())
}

fn string_list(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().all(js_json::is_js_string))
}

fn is_pending_relay_removal(record: &Map<String, Value>) -> bool {
    nonempty(record, "relay") && nonempty(record, "shareId") && nonempty(record, "gatewayToken")
}

fn is_viewer_plugin_policy(value: &Value) -> bool {
    let Some(record) = value.as_object() else {
        return false;
    };
    nonempty(record, "plugin")
        && matches!(
            record.get("mode").and_then(js_json::js_str),
            Some("all" | "none" | "selected")
        )
        && (record.get("endpoints").is_none() || string_list(record.get("endpoints")))
}

fn optional(record: &Map<String, Value>, key: &str, check: impl Fn(&Value) -> bool) -> bool {
    record.get(key).is_none_or(check)
}

fn is_persisted_owner_share(record: &Map<String, Value>) -> bool {
    nonempty(record, "shareId")
        && match record.get("sessionIds") {
            None => nonempty(record, "sessionId"),
            Some(list) => list.as_array().is_some_and(|ids| {
                !ids.is_empty()
                    && ids
                        .iter()
                        .all(|id| js_json::js_str(id).is_some_and(|s| !s.is_empty()))
            }),
        }
        && record
            .get("sessionTitle")
            .is_some_and(js_json::is_js_string)
        && matches!(
            record.get("accessMode").and_then(js_json::js_str),
            Some("open" | "selected" | "approval")
        )
        && nonempty(record, "relay")
        && nonempty(record, "gatewayToken")
        && string_list(record.get("allowedSubjectIds"))
        && optional(record, "access", is_share_access_summary)
        && record.get("createdAt").is_some_and(js_json::is_js_string)
        && optional(record, "expiresAt", js_json::is_js_string)
        && optional(record, "allowsFork", Value::is_boolean)
        && optional(record, "viewerPlugins", |v| {
            v.as_array()
                .is_some_and(|list| list.iter().all(is_viewer_plugin_policy))
        })
        && optional(record, "viewerPluginAccess", |v| {
            ViewerPluginAccess::parse(Some(v)).is_some()
        })
        && optional(record, "sessionMode", |v| {
            matches!(js_json::js_str(v), Some("view" | "write"))
        })
}

fn is_share_access_summary(value: &Value) -> bool {
    let Some(record) = value.as_object() else {
        return false;
    };
    matches!(
        record.get("mode").and_then(js_json::js_str),
        Some("open" | "selected" | "approval")
    ) && record
        .get("selected")
        .and_then(Value::as_array)
        .is_some_and(|list| list.iter().all(is_share_access_selection))
        && string_list(record.get("deploymentAllowedSubjectIds"))
        && string_list(record.get("shareAllowedSubjectIds"))
        && record
            .get("broadenedByDeploymentSubjects")
            .is_some_and(Value::is_boolean)
        && record.get("identityKeyAcl") == Some(&Value::Bool(true))
}

fn is_share_access_selection(value: &Value) -> bool {
    value.as_object().is_some_and(|record| {
        ["providerId", "tenantId", "subjectId", "identityKey"]
            .iter()
            .all(|key| nonempty(record, key))
    })
}

/// The document `writeOwnerState` writes (`JSON.stringify(..., null, 2)`); `Err` is V8's
/// `RangeError` message where that stringify overflows (see `js_json::stringify_overflows`).
pub fn owner_state_document<'a>(
    relay_url: Option<&str>,
    instance_id: &str,
    shares: impl IntoIterator<Item = &'a OwnerShare>,
    pending_removals: impl IntoIterator<Item = &'a PendingRelayRemoval>,
) -> Result<String, String> {
    let persisted: Vec<Value> = shares
        .into_iter()
        .map(|share| {
            let mut m = Map::new();
            m.insert("shareId".into(), share.share_id.clone().into());
            m.insert("sessionIds".into(), share.session_ids.clone().into());
            m.insert("sessionTitle".into(), share.session_title.clone().into());
            m.insert("accessMode".into(), share.access_mode.name().into());
            m.insert("relay".into(), share.relay.clone().into());
            m.insert("gatewayToken".into(), share.gateway_token.clone().into());
            m.insert(
                "allowedSubjectIds".into(),
                share.allowed_subject_ids.clone().into(),
            );
            if let Some(access) = &share.access {
                m.insert("access".into(), js_json::deep_clone(access));
            }
            m.insert("createdAt".into(), share.created_at.clone().into());
            if let Some(expires_at) = &share.expires_at {
                m.insert("expiresAt".into(), expires_at.clone().into());
            }
            if share.allows_fork {
                m.insert("allowsFork".into(), true.into());
            }
            m.insert("sessionMode".into(), share.session_mode.name().into());
            if let Some(plugins) = &share.viewer_plugins {
                m.insert(
                    "viewerPlugins".into(),
                    Value::Array(plugins.iter().map(|p| js_json::deep_clone(p)).collect()),
                );
            }
            if let Some(access) = share.viewer_plugin_access {
                m.insert("viewerPluginAccess".into(), access.name().into());
            }
            Value::Object(m)
        })
        .collect();
    let removals: Vec<Value> = pending_removals
        .into_iter()
        .map(|entry| {
            let mut m = Map::new();
            m.insert("relay".into(), entry.relay.clone().into());
            m.insert("shareId".into(), entry.share_id.clone().into());
            m.insert("gatewayToken".into(), entry.gateway_token.clone().into());
            Value::Object(m)
        })
        .collect();
    let mut document = Map::new();
    document.insert("instanceId".into(), instance_id.into());
    if let Some(relay_url) = relay_url {
        document.insert("relayUrl".into(), relay_url.into());
    }
    document.insert("shares".into(), Value::Array(persisted));
    if !removals.is_empty() {
        document.insert("pendingRemovals".into(), Value::Array(removals));
    }
    let document = JsJson::from_held(Value::Object(document));
    if js_json::stringify_overflows(&document, true) {
        return Err(format!("RangeError: {}", js_json::STACK_OVERFLOW));
    }
    Ok(js_json::stringify_pretty(&document))
}

/// Serializes owner-state writes so the newest content lands last.
static OWNER_STATE_WRITES: Mutex<()> = Mutex::new(());

/// `writeOwnerState`: write the document atomically (mode 0600, directory 0700). A failed write
/// leaves the next one free to run. A document `JSON.stringify` cannot write fails before any
/// file or directory is touched.
pub fn write_owner_state<'a>(
    file: &Path,
    relay_url: Option<&str>,
    instance_id: &str,
    shares: impl IntoIterator<Item = &'a OwnerShare>,
    pending_removals: impl IntoIterator<Item = &'a PendingRelayRemoval>,
) -> std::io::Result<()> {
    let content = owner_state_document(relay_url, instance_id, shares, pending_removals)
        .map_err(std::io::Error::other)?;
    let _turn = OWNER_STATE_WRITES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    crate::atomic_write::write_file_atomic(file, content.as_bytes(), 0o600, Some(0o700))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// owner-persistence.spec.ts `share`: every optional fact stated.
    fn share() -> OwnerShare {
        OwnerShare {
            share_id: "share-one".into(),
            session_ids: vec!["session-one".into()],
            session_title: "Review the migration".into(),
            access_mode: AccessMode::Selected,
            link: "https://relay.example/?shareId=share-one".into(),
            relay: "https://relay.example/".into(),
            gateway_token: "gateway-token".into(),
            allowed_subject_ids: vec!["feishu:tenant-a:ou_reader".into()],
            access: Some(JsJson::from_plain(json!({
                "mode": "approval",
                "selected": [{"providerId": "feishu", "tenantId": "tenant-a", "subjectId": "ou_reader", "identityKey": "feishu:tenant-a:ou_reader"}],
                "deploymentAllowedSubjectIds": [],
                "shareAllowedSubjectIds": ["feishu:tenant-a:ou_reader"],
                "broadenedByDeploymentSubjects": false,
                "identityKeyAcl": true,
            }))),
            revision: 1.0,
            created_at: "2026-10-01T00:00:00.000Z".into(),
            expires_at: Some("2026-11-01T00:00:00.000Z".into()),
            allows_fork: true,
            session_mode: ViewerSessionMode::Write,
            viewer_plugins: Some(vec![JsJson::from_plain(
                json!({"plugin": "ui-chat", "mode": "all"}),
            )]),
            viewer_plugin_access: None,
            reconnect_stopped: None,
            online: false,
        }
    }

    fn file() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("owner-state.json");
        (dir, path)
    }

    fn load_text(text: &str) -> Result<LoadedOwnerState, String> {
        let (_dir, path) = file();
        std::fs::write(&path, text).unwrap();
        load_owner_state(&path)
    }

    fn refusal(value: Value) -> String {
        match load_text(&value.to_string()) {
            Ok(_) => "loaded".into(),
            Err(message) => message,
        }
    }

    fn minimal(extra: Value) -> Value {
        let mut record = json!({
            "shareId": "share-one", "sessionId": "s", "sessionTitle": "t", "accessMode": "open",
            "relay": "https://relay.example/", "gatewayToken": "g", "allowedSubjectIds": [], "createdAt": "now",
        });
        for (key, value) in extra.as_object().unwrap() {
            record[key] = value.clone();
        }
        json!({ "shares": [record] })
    }

    #[test]
    fn every_stored_fact_round_trips() {
        let (_dir, path) = file();
        let removal = PendingRelayRemoval {
            relay: "https://relay.example/".into(),
            share_id: "share-two".into(),
            gateway_token: "token-two".into(),
        };
        write_owner_state(
            &path,
            Some("https://relay.example/"),
            "instance-one",
            [&share()],
            [&removal],
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let loaded = load_owner_state(&path).unwrap();
        assert_eq!(loaded.instance_id, "instance-one");
        assert_eq!(loaded.relay_url.as_deref(), Some("https://relay.example"));
        assert_eq!(
            loaded.pending_removals["share-two"],
            PendingRelayRemoval {
                relay: "https://relay.example".into(),
                ..removal
            }
        );
        let restored = &loaded.shares["share-one"];
        assert_eq!(restored.link, "https://relay.example/?shareId=share-one");
        assert_eq!(restored.relay, "https://relay.example");
        assert_eq!(restored.access_mode, AccessMode::Selected);
        assert_eq!(restored.access.as_ref().unwrap()["mode"], "selected");
        assert_eq!(
            restored.expires_at.as_deref(),
            Some("2026-11-01T00:00:00.000Z")
        );
        assert!(restored.allows_fork && !restored.online);
        assert_eq!(restored.session_mode, ViewerSessionMode::Write);
        assert_eq!(restored.viewer_plugins, share().viewer_plugins);
        assert_eq!(
            restored.viewer_plugin_access,
            Some(ViewerPluginAccess::Custom)
        );
        assert_eq!(restored.revision, 1.0);
        // The document is the original's `JSON.stringify(..., null, 2)` field order.
        // Codex a4: a literal U+FDD0 in a share ID is encoded once, as `encodeURIComponent` does,
        // and a lone unit throws `URIError` as in Node.
        let text = std::fs::read_to_string(&path).unwrap();
        let marked = text.replace("\"share-one\"", "\"share-\u{FDD0}\u{F0000}\"");
        let loaded = parse_owner_state(&marked, &path).unwrap();
        let (id, share) = loaded.shares.first().unwrap();
        // Held: the literal marker is doubled in memory and written back as one character.
        assert_eq!(js_string::well_formed(id), "share-\u{FDD0}\u{F0000}");
        assert_eq!(
            share.link,
            "https://relay.example/?shareId=share-%EF%B7%90%F3%B0%80%80"
        );
        let lone = text.replace("\"share-one\"", "\"share-\\ud800\"");
        assert_eq!(
            parse_owner_state(&lone, &path).unwrap_err(),
            "URI malformed"
        );
        // Codex a5: a lone unit in a session id or title is copied through a reload and rewrite.
        let lone_session = text
            .replace("\"session-one\"", "\"session-\\ud800\"")
            .replace("\"sessionTitle\": \"", "\"sessionTitle\": \"\\udc00");
        let loaded = parse_owner_state(&lone_session, &path).unwrap();
        let share = &loaded.shares["share-one"];
        assert_eq!(
            js_string::units(&share.session_ids[0]).last(),
            Some(&0xD800)
        );
        assert_eq!(
            js_string::units(&share.session_title).first(),
            Some(&0xDC00)
        );
        let copy = path.with_extension("copy.json");
        write_owner_state(&copy, None, "instance-one", [share], []).unwrap();
        let written = std::fs::read_to_string(&copy).unwrap();
        assert!(written.contains("\"session-\\ud800\""), "{written}");
        assert!(written.contains("\"sessionTitle\": \"\\udc00"), "{written}");
        assert!(text.starts_with("{\n  \"instanceId\": \"instance-one\",\n  \"relayUrl\": \"https://relay.example/\",\n  \"shares\": [\n    {\n      \"shareId\": \"share-one\",\n      \"sessionIds\": [\n        \"session-one\"\n      ],"));
    }

    /// Codex a6: `1e400` is a number to `typeof`, so it is no id; a relay is parsed as the
    /// JavaScript string (a literal U+FDD0 encodes once).
    #[test]
    fn held_infinity_is_no_string_and_relays_read_the_javascript_text() {
        let infinite = |extra: Value| {
            let text = minimal(extra).to_string().replace("\"INF\"", "1e400");
            match load_text(&text) {
                Ok(_) => "loaded".to_owned(),
                Err(message) => message,
            }
        };
        assert_eq!(infinite(json!({})), "loaded");
        for extra in [
            json!({"sessionId": "INF"}),
            json!({"sessionIds": ["INF"]}),
            json!({"allowedSubjectIds": ["INF"]}),
            json!({"sessionTitle": "INF"}),
            json!({"createdAt": "INF"}),
        ] {
            assert!(infinite(extra.clone()).contains("invalid"), "{extra}");
        }
        let marked = minimal(json!({"relay": "https://relay.example/team\u{FDD0}"})).to_string();
        let loaded = load_text(&marked).unwrap();
        let share = &loaded.shares["share-one"];
        assert_eq!(share.relay, "https://relay.example/team%EF%B7%90");
        assert_eq!(
            share.link,
            "https://relay.example/team%EF%B7%90/?shareId=share-one"
        );
        let document = json!({"relayUrl": "https://relay.example/\u{FDD0}", "shares": [],
            "pendingRemovals": [{"relay": "https://relay.example/\u{FDD0}", "shareId": "s", "gatewayToken": "g"}]});
        let loaded = load_text(&document.to_string()).unwrap();
        assert_eq!(
            loaded.relay_url.as_deref(),
            Some("https://relay.example/%EF%B7%90")
        );
        assert_eq!(
            loaded.pending_removals["s"].relay,
            "https://relay.example/%EF%B7%90"
        );
    }

    #[test]
    fn plugin_switches_legacy_records_and_minimal_writes() {
        let (_dir, path) = file();
        let mut all = share();
        all.share_id = "share-all".into();
        all.viewer_plugin_access = Some(ViewerPluginAccess::All);
        let mut none = share();
        none.share_id = "share-none".into();
        none.viewer_plugins = None;
        none.viewer_plugin_access = Some(ViewerPluginAccess::None);
        let mut custom = share();
        custom.share_id = "share-custom".into();
        custom.viewer_plugin_access = Some(ViewerPluginAccess::Custom);
        let mut multi = share();
        multi.share_id = "share-multi".into();
        multi.session_ids = vec!["session-one".into(), "session-two".into()];
        write_owner_state(
            &path,
            None,
            "instance-one",
            [&all, &none, &custom, &multi],
            [],
        )
        .unwrap();
        let loaded = load_owner_state(&path).unwrap();
        let access = |id: &str| loaded.shares[id].viewer_plugin_access;
        assert_eq!(access("share-all"), Some(ViewerPluginAccess::All));
        assert_eq!(access("share-none"), Some(ViewerPluginAccess::None));
        assert_eq!(access("share-custom"), Some(ViewerPluginAccess::Custom));
        assert_eq!(
            loaded.shares["share-multi"].session_ids,
            ["session-one", "session-two"]
        );

        let legacy = load_text(
            &minimal(json!({"accessMode": "approval", "sessionTitle": "Review the migration"}))
                .to_string(),
        )
        .unwrap();
        let restored = &legacy.shares["share-one"];
        assert_eq!(restored.relay, "https://relay.example");
        assert_eq!(restored.access_mode, AccessMode::Selected);
        assert!(!restored.allows_fork);
        assert_eq!(restored.session_mode, ViewerSessionMode::View);
        assert_eq!(restored.session_ids, ["s"]);
        let plugins = load_text(
            &minimal(json!({"viewerPlugins": [{"plugin": "mekGit", "mode": "all"}]})).to_string(),
        )
        .unwrap();
        assert_eq!(
            plugins.shares["share-one"].viewer_plugin_access,
            Some(ViewerPluginAccess::Custom)
        );
        let caps = load_text(&minimal(json!({"viewerCapabilities": [{"plugin": "ui-chat", "readable": ["session/list"], "writable": []}]})).to_string()).unwrap();
        assert_eq!(caps.shares["share-one"].viewer_plugins, None);

        let mut plain = share();
        plain.access = None;
        plain.expires_at = None;
        plain.viewer_plugins = None;
        plain.allows_fork = false;
        write_owner_state(&path, None, "instance-one", [&plain], []).unwrap();
        let loaded = load_owner_state(&path).unwrap();
        let restored = &loaded.shares["share-one"];
        assert!(
            !restored.allows_fork && restored.access.is_none() && restored.expires_at.is_none()
        );
        assert_eq!(restored.viewer_plugins, None);
        assert_eq!((loaded.relay_url, loaded.pending_removals.len()), (None, 0));

        let fresh = load_owner_state(&path.with_file_name("missing.json")).unwrap();
        assert!(
            !fresh.instance_id.is_empty() && fresh.shares.is_empty() && fresh.relay_url.is_none()
        );
        // A parent that is a regular file refuses the write, twice.
        let blocked = path.with_file_name("blocked");
        std::fs::write(&blocked, "occupied").unwrap();
        assert!(write_owner_state(&blocked.join("state.json"), None, "i", [], []).is_err());
        assert!(write_owner_state(&blocked.join("state.json"), None, "i", [], []).is_err());
    }

    #[test]
    fn unusable_documents_are_refused() {
        let invalid = "invalid owner state file";
        for text in ["{ not json", "[]", "{}", "3"] {
            assert!(load_text(text).unwrap_err().contains(invalid), "{text}");
        }
        assert!(refusal(json!({"shares": [], "relayUrl": 3})).contains(invalid));
        assert!(refusal(json!({"shares": [], "relayUrl": ""})).contains(invalid));
        assert!(refusal(json!({"shares": [], "relayUrl": "not a url"}))
            .contains("liveshare relayUrl must be an absolute URL"));
        assert!(refusal(json!({"shares": [3]})).contains(invalid));
        assert!(refusal(minimal(
            json!({"accessMode": "open", "sessionMode": "owner"})
        ))
        .contains(invalid));
        assert!(refusal(minimal(json!({"access": 3}))).contains(invalid));
        let mut no_relay = minimal(json!({}));
        no_relay["shares"][0]
            .as_object_mut()
            .unwrap()
            .remove("relay");
        assert!(refusal(no_relay).contains(invalid));
        assert!(refusal(minimal(json!({"viewerPlugins": 3}))).contains(invalid));
        for entry in [
            json!({"plugin": 3, "mode": "all"}),
            json!({"plugin": "", "mode": "all"}),
            json!({"plugin": "ui-chat", "mode": "sometimes"}),
            json!({"plugin": "ui-chat", "mode": "selected", "endpoints": "session/list"}),
            json!({"plugin": "ui-chat", "mode": "selected", "endpoints": [3]}),
        ] {
            assert!(
                refusal(minimal(json!({"viewerPlugins": [entry.clone()]}))).contains(invalid),
                "{entry}"
            );
        }
        assert!(refusal(minimal(json!({"viewerPluginAccess": "sometimes"}))).contains(invalid));
        assert_eq!(
            refusal(json!({"shares": [], "pendingRemovals": 3})),
            "loaded"
        );
        for entry in [
            json!(3),
            json!({"relay": 3, "shareId": "s", "gatewayToken": "g"}),
            json!({"relay": "", "shareId": "s", "gatewayToken": "g"}),
            json!({"relay": "https://relay.example", "shareId": 3, "gatewayToken": "g"}),
            json!({"relay": "https://relay.example", "shareId": "", "gatewayToken": "g"}),
            json!({"relay": "https://relay.example", "shareId": "s", "gatewayToken": 3}),
            json!({"relay": "https://relay.example", "shareId": "s", "gatewayToken": ""}),
        ] {
            assert!(
                refusal(json!({"shares": [], "pendingRemovals": [entry.clone()]}))
                    .contains(invalid),
                "{entry}"
            );
        }
        assert_eq!(stored_access_mode("approval"), AccessMode::Selected);
        assert_eq!(stored_access_mode("open"), AccessMode::Open);
        assert_eq!(stored_access_mode("selected"), AccessMode::Selected);
    }
}
