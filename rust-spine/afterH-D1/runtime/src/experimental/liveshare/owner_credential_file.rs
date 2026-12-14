//! Port of `src/host/owner-credential-file.ts`: the owner credential kept beside the owner state
//! file, bound to one Relay address.

use std::path::Path;

use serde_json::{Map, Value};

use super::base64_url::from_base64_url;
use crate::experimental::liveshare_protocol::{js_date::date_parse, js_json};
use crate::experimental::timeline::checkpoint::iso_string;

/// One stored credential and the Relay address it was issued for (`StoredOwnerCredential`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredOwnerCredential {
    pub relay: String,
    pub credential: String,
    pub expires_at: Option<String>,
    pub display_name: Option<String>,
    pub subject_id: Option<String>,
    pub avatar_url: Option<String>,
}

impl StoredOwnerCredential {
    /// The JSON object `saveOwnerCredential` writes, in its key order.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("relay".into(), self.relay.clone().into());
        m.insert("credential".into(), self.credential.clone().into());
        for (key, value) in [
            ("expiresAt", &self.expires_at),
            ("displayName", &self.display_name),
            ("subjectId", &self.subject_id),
            ("avatarUrl", &self.avatar_url),
        ] {
            if let Some(value) = value {
                m.insert(key.into(), value.clone().into());
            }
        }
        Value::Object(m)
    }
}

/// `typeof value[key] === 'string'`: a held `Infinity` (`1e400` in the file) is a number.
fn text(value: &Map<String, Value>, key: &str) -> Option<String> {
    value.get(key).and_then(js_json::js_str).map(str::to_owned)
}

fn nonempty(value: &Map<String, Value>, key: &str) -> Option<String> {
    text(value, key).filter(|s| !s.is_empty())
}

/// `loadOwnerCredential(file)`: `None` when the file is absent, unreadable, or lacks its binding.
pub fn load_owner_credential(file: &Path) -> Option<StoredOwnerCredential> {
    let bytes = std::fs::read(file).ok()?;
    parse_owner_credential(&String::from_utf8_lossy(&bytes))
}

/// The document half of [`load_owner_credential`].
pub fn parse_owner_credential(raw: &str) -> Option<StoredOwnerCredential> {
    // Held text, as `JSON.parse` keeps it (Relay-supplied names are copied through).
    let parsed = js_json::parse(raw)?;
    // `typeof parsed === 'object'`: an array passes and then names no binding.
    let empty = Map::new();
    let value = match parsed.as_held() {
        Value::Object(map) => map,
        Value::Array(_) => &empty,
        _ => return None,
    };
    Some(StoredOwnerCredential {
        relay: nonempty(value, "relay")?,
        credential: nonempty(value, "credential")?,
        expires_at: text(value, "expiresAt"),
        display_name: text(value, "displayName"),
        subject_id: text(value, "subjectId"),
        avatar_url: nonempty(value, "avatarUrl"),
    })
}

/// `saveOwnerCredential(file, value)`: write `<file>.tmp` with mode 0600, then rename it over the
/// file, creating the directory first.
pub fn save_owner_credential(file: &Path, value: &StoredOwnerCredential) -> std::io::Result<()> {
    if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = std::path::PathBuf::from(temporary);
    let content = js_json::stringify_held_pretty(&value.to_value());
    write_private(&temporary, content.as_bytes())?;
    std::fs::rename(&temporary, file)
}

/// `writeFileSync(path, content, { mode: 0o600 })`: the mode applies when the file is created.
fn write_private(path: &Path, content: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(content)
}

/// Identity facts read out of a credential without verifying it (`decodeOwnerCredential`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DecodedOwnerCredential {
    pub expires_at: Option<String>,
    pub display_name: Option<String>,
    pub subject_id: Option<String>,
    pub avatar_url: Option<String>,
}

/// `decodeOwnerCredential(credential)`: `Ok(None)` when the token is not a signed payload. `Err` is
/// the `RangeError` `toISOString` throws for a finite expiry outside the Date range.
pub fn decode_owner_credential(credential: &str) -> Result<Option<DecodedOwnerCredential>, String> {
    // `lastIndexOf('.')` counts UTF-16 units; only its sign and the prefix matter here.
    let Some(dot) = credential.rfind('.').filter(|&dot| dot > 0) else {
        return Ok(None);
    };
    let bytes = from_base64_url(&credential[..dot]);
    let Some(payload) = js_json::parse(&String::from_utf8_lossy(&bytes)) else {
        return Ok(None);
    };
    let Some(value) = payload.as_object() else {
        // An array is an object to `typeof` and names no facts.
        return Ok(payload.is_array().then(DecodedOwnerCredential::default));
    };
    let expires_at = match value.get("expiresAt").and_then(Value::as_f64) {
        Some(ms) if ms.is_finite() => Some(iso_string(ms)?),
        _ => None,
    };
    Ok(Some(DecodedOwnerCredential {
        expires_at,
        display_name: nonempty(value, "displayName"),
        subject_id: nonempty(value, "subjectId"),
        avatar_url: nonempty(value, "avatarUrl"),
    }))
}

/// `reportedOwnerCredentialExpiry(reported)`: the Relay's reported horizon as an ISO time.
pub fn reported_owner_credential_expiry(reported: Option<&Value>) -> Option<String> {
    let text = js_json::js_str(reported?).filter(|s| !s.is_empty())?;
    let parsed = date_parse(text)?;
    iso_string(parsed).ok()
}

/// `OwnerIdentityState` for a stored credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerCredentialState {
    Verified,
    Expired,
    Unverified,
}

impl OwnerCredentialState {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Expired => "expired",
            Self::Unverified => "unverified",
        }
    }
}

/// `ownerCredentialState(stored, relay, now)`.
pub fn owner_credential_state(
    stored: Option<&StoredOwnerCredential>,
    relay: &str,
    now: f64,
) -> OwnerCredentialState {
    let Some(stored) = stored.filter(|s| s.relay == relay) else {
        return OwnerCredentialState::Unverified;
    };
    let Some(expires_at) = &stored.expires_at else {
        return OwnerCredentialState::Verified;
    };
    match date_parse(expires_at) {
        Some(at) if at > now => OwnerCredentialState::Verified,
        _ => OwnerCredentialState::Expired,
    }
}

/// `clearOwnerCredential(file)`: `rmSync(file, { force: true })`.
pub fn clear_owner_credential(file: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// host-owner-credential-file.spec.ts `credential`: base64url JSON, a dot, a signature.
    fn credential(payload: &Value) -> String {
        format!(
            "{}.signature",
            super::super::base64_url::base64_url(payload.to_string().as_bytes())
        )
    }

    fn stored(relay: &str, expires_at: Option<&str>) -> StoredOwnerCredential {
        StoredOwnerCredential {
            relay: relay.into(),
            credential: "token".into(),
            expires_at: expires_at.map(str::to_owned),
            display_name: None,
            subject_id: None,
            avatar_url: None,
        }
    }

    #[test]
    fn the_file_round_trips_and_refuses_what_states_no_binding() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("owner-credential.json");
        let full = StoredOwnerCredential {
            relay: "https://relay.example".into(),
            credential: credential(
                &json!({"expiresAt": 1_800_000_000_000u64, "displayName": "许翰翔", "subjectId": "ou_owner"}),
            ),
            expires_at: Some("2027-01-15T08:00:00.000Z".into()),
            display_name: Some("许翰翔".into()),
            subject_id: Some("ou_owner".into()),
            avatar_url: Some("https://cdn.example/owner.png".into()),
        };
        save_owner_credential(&file, &full).unwrap();
        assert_eq!(load_owner_credential(&file), Some(full.clone()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        clear_owner_credential(&file).unwrap();
        assert_eq!(load_owner_credential(&file), None);
        clear_owner_credential(&file).unwrap();
        for text in [
            "{ not json",
            "3",
            "null",
            r#"{"credential":"token"}"#,
            r#"{"relay":"","credential":"token"}"#,
            r#"{"relay":"https://relay.example"}"#,
            r#"{"relay":"https://relay.example","credential":""}"#,
        ] {
            assert_eq!(parse_owner_credential(text), None, "{text}");
        }
        let mut subject = stored("https://relay.example", None);
        subject.subject_id = Some("ou_owner".into());
        assert_eq!(
            parse_owner_credential(
                r#"{"relay":"https://relay.example","credential":"token","subjectId":"ou_owner"}"#
            ),
            Some(subject)
        );
        assert_eq!(
            parse_owner_credential(
                r#"{"relay":"https://relay.example","credential":"token","avatarUrl":""}"#
            ),
            Some(stored("https://relay.example", None))
        );
    }

    #[test]
    fn a_payload_is_read_without_verification() {
        let decoded = decode_owner_credential(&credential(&json!({
            "expiresAt": 1_767_225_600_000u64, "displayName": "许翰翔", "subjectId": "ou_owner",
            "avatarUrl": "https://cdn.example/owner.png",
        })));
        assert_eq!(
            decoded,
            Ok(Some(DecodedOwnerCredential {
                expires_at: Some("2026-01-01T00:00:00.000Z".into()),
                display_name: Some("许翰翔".into()),
                subject_id: Some("ou_owner".into()),
                avatar_url: Some("https://cdn.example/owner.png".into()),
            }))
        );
        let empty =
            json!({"expiresAt": "tomorrow", "displayName": "", "subjectId": "", "avatarUrl": ""});
        assert_eq!(
            decode_owner_credential(&credential(&empty)),
            Ok(Some(DecodedOwnerCredential::default()))
        );
        assert_eq!(
            decode_owner_credential(&credential(&json!({}))),
            Ok(Some(DecodedOwnerCredential::default()))
        );
        for token in ["token", ".signature", "not-base64!.signature"] {
            assert_eq!(decode_owner_credential(token), Ok(None), "{token}");
        }
        assert_eq!(decode_owner_credential(&credential(&json!(3))), Ok(None));
        assert_eq!(decode_owner_credential(&credential(&Value::Null)), Ok(None));
    }

    #[test]
    fn horizon_and_state() {
        assert_eq!(
            reported_owner_credential_expiry(Some(&json!("2027-01-15T08:00:00Z"))).as_deref(),
            Some("2027-01-15T08:00:00.000Z")
        );
        for unreadable in [
            Value::Null,
            json!(""),
            json!("tomorrow"),
            json!(1_767_225_600_000u64),
        ] {
            assert_eq!(
                reported_owner_credential_expiry(Some(&unreadable)),
                None,
                "{unreadable}"
            );
        }
        assert_eq!(reported_owner_credential_expiry(None), None);
        let now = 1_792_713_600_000.0; // 2026-10-23T00:00:00Z
        let relay = "https://relay.example";
        let state = |s: Option<StoredOwnerCredential>| {
            owner_credential_state(s.as_ref(), relay, now).name()
        };
        assert_eq!(state(None), "unverified");
        assert_eq!(
            state(Some(stored("https://other.example", None))),
            "unverified"
        );
        assert_eq!(state(Some(stored(relay, None))), "verified");
        assert_eq!(
            state(Some(stored(relay, Some("2026-12-01T00:00:00Z")))),
            "verified"
        );
        assert_eq!(
            state(Some(stored(relay, Some("2026-01-01T00:00:00Z")))),
            "expired"
        );
        assert_eq!(state(Some(stored(relay, Some("not-a-date")))), "expired");
    }

    /// Codex a6: `1e400` is a number to `typeof`, so it is no credential (or other text field).
    #[test]
    fn a_held_infinity_is_no_credential() {
        let doc = |field: &str| {
            let mut doc = json!({"relay": "https://relay.example", "credential": "c",
                "subjectId": "u", "displayName": "d"});
            doc[field] = json!("INF");
            doc.to_string().replace("\"INF\"", "1e400")
        };
        assert_eq!(parse_owner_credential(&doc("credential")), None);
        assert_eq!(parse_owner_credential(&doc("relay")), None);
        let read = parse_owner_credential(&doc("subjectId")).unwrap();
        assert_eq!(read.subject_id, None);
        let read = parse_owner_credential(&doc("displayName")).unwrap();
        assert_eq!(read.display_name, None);
        assert_eq!(
            reported_owner_credential_expiry(Some(&Value::from(js_json::INFINITY))),
            None
        );
    }
}
