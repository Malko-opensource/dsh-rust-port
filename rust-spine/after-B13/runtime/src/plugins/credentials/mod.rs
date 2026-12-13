//! The credential-reference seam (packages/credentials/credentials) and its
//! file-backed provider (packages/credentials/credentials-local).
//!
//! Settings and composition files carry *references* to secrets
//! (environment-variable names) while providers own the values. A reference
//! answers "what is behind this variable", a `<scope>/<id>`
//! [`credential_key`] answers "what credential does this plugin hold for this
//! id". `ctx.credentials` is the `credentials` service ([`Credentials`]); its
//! two update events fan out with contained listener failures.
pub mod local;

#[cfg(test)]
mod tests;

use crate::launch_environment::{Snapshot, Source, CONTEXT_KEY};
use crate::plugin_host::events::Event;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// One resolved credential value and the source layer that supplied it.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedCredential {
    /// The non-empty secret value.
    pub value: String,
    /// Provider-defined source layer id (`file`, `env`, `project-env`, `user-env`).
    pub source: String,
}

impl ResolvedCredential {
    pub fn to_json(&self) -> Value {
        json!({"value": self.value, "source": self.source})
    }
}

/// `CredentialInfo`: configuration facts and an optional masked preview.
#[derive(Clone, Debug, PartialEq)]
pub struct CredentialInfo {
    pub configured: bool,
    pub source: Option<String>,
    pub writable: bool,
    pub masked: Option<String>,
}

impl CredentialInfo {
    pub fn to_json(&self) -> Value {
        let mut out = json!({"configured": self.configured});
        if let Some(source) = &self.source {
            out["source"] = json!(source);
        }
        out["writable"] = json!(self.writable);
        if let Some(masked) = &self.masked {
            out["masked"] = json!(masked);
        }
        out
    }
}

/// `CredentialRecord`: an api key with provider environment values, or an
/// owner-defined grant payload the seam never interprets.
#[derive(Clone, Debug, PartialEq)]
pub enum CredentialRecord {
    ApiKey {
        key: Option<String>,
        env: Option<BTreeMap<String, String>>,
    },
    Grant {
        payload: Value,
    },
}

impl CredentialRecord {
    /// The discriminant (`api-key` or `grant`).
    pub fn kind(&self) -> &'static str {
        match self {
            CredentialRecord::ApiKey { .. } => "api-key",
            CredentialRecord::Grant { .. } => "grant",
        }
    }

    /// The record as the document stores it (`{ kind, key?, env? }`, `{ kind, payload }`).
    pub fn to_json(&self) -> Value {
        match self {
            CredentialRecord::ApiKey { key, env } => {
                let mut out = Map::new();
                out.insert("kind".into(), json!("api-key"));
                if let Some(key) = key {
                    out.insert("key".into(), json!(key));
                }
                if let Some(env) = env {
                    out.insert("env".into(), json!(env));
                }
                Value::Object(out)
            }
            CredentialRecord::Grant { payload } => json!({"kind": "grant", "payload": payload}),
        }
    }
}

/// `CredentialRecordInfo`: presence and writability, never the value.
#[derive(Clone, Debug, PartialEq)]
pub struct CredentialRecordInfo {
    pub configured: bool,
    pub kind: Option<&'static str>,
    pub writable: bool,
}

/// `CredentialRecordEntry`: one stored record's address and tag.
#[derive(Clone, Debug, PartialEq)]
pub struct CredentialRecordEntry {
    pub key: String,
    pub kind: &'static str,
}

/// The `mutate` of [`CredentialProvider::modify_record`]: receives the
/// current record and returns its replacement, or `None` to leave it.
pub type Mutate =
    Box<dyn FnOnce(Option<CredentialRecord>) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>> + Send>;

/// `CredentialProvider`, the abstract service over the two key spaces.
/// Errors carry the original's messages.
pub trait CredentialProvider: Send + Sync {
    /// `resolve(ref)`: the value and its source, or `None` while unconfigured.
    fn resolve(&self, reference: &str) -> BoxFuture<'static, Result<Option<ResolvedCredential>, String>>;
    /// `describe(ref)` for configuration surfaces.
    fn describe(&self, reference: &str) -> BoxFuture<'static, Result<CredentialInfo, String>>;
    /// `set(ref, value)`: store a non-empty value in the managed source.
    fn set(&self, reference: &str, value: &str) -> BoxFuture<'static, Result<(), String>>;
    /// `unset(ref)`: remove from the managed source; absent is a no-op.
    fn unset(&self, reference: &str) -> BoxFuture<'static, Result<(), String>>;
    /// `readRecord(key)`.
    fn read_record(&self, key: &str) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>>;
    /// `describeRecord(key)`.
    fn describe_record(&self, key: &str) -> BoxFuture<'static, Result<CredentialRecordInfo, String>>;
    /// `listRecords()`.
    fn list_records(&self) -> BoxFuture<'static, Result<Vec<CredentialRecordEntry>, String>>;
    /// `modifyRecord(key, mutate)`: the serialized read-modify-write.
    fn modify_record(&self, key: &str, mutate: Mutate) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>>;
    /// `deleteRecord(key)`.
    fn delete_record(&self, key: &str) -> BoxFuture<'static, Result<(), String>>;
}

/// The `credentials` service value (`ctx.credentials`).
pub struct Credentials(pub Arc<dyn CredentialProvider>);

impl std::ops::Deref for Credentials {
    type Target = dyn CredentialProvider;
    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

/// `credentials/reference-updated` (emit): a committed change to a
/// provider-managed reference.
pub struct ReferenceUpdated;
impl Event for ReferenceUpdated {
    const NAME: &'static str = "credentials/reference-updated";
    type Listener = dyn Fn(&str) + Send + Sync;
}

/// `credentials/record-updated` (emit): a committed change to a stored record.
pub struct RecordUpdated;
impl Event for RecordUpdated {
    const NAME: &'static str = "credentials/record-updated";
    type Listener = dyn Fn(&str) + Send + Sync;
}

const REF_PATTERN: &str = "/^[A-Za-z_][A-Za-z0-9_]*$/";
const KEY_SEGMENT_PATTERN: &str = "/^[a-z][a-z0-9-]*$/";

/// `isCredentialRefName(value)`: a POSIX shell identifier.
pub fn is_credential_ref_name(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// `credentialRef(value)`; the error is the original's TypeError message.
pub fn credential_ref(value: &str) -> Result<String, String> {
    if !is_credential_ref_name(value) {
        return Err(format!("credential ref \"{value}\" must match {REF_PATTERN}"));
    }
    Ok(value.to_owned())
}

/// `isCredentialKeySegment(value)`: a lowercase hyphenated identifier.
pub fn is_credential_key_segment(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `credentialKey(scope, id)`.
pub fn credential_key(scope: &str, id: &str) -> Result<String, String> {
    for segment in [scope, id] {
        if !is_credential_key_segment(segment) {
            return Err(format!("credential key segment \"{segment}\" must match {KEY_SEGMENT_PATTERN}"));
        }
    }
    Ok(format!("{scope}/{id}"))
}

/// `parseCredentialKey(value)`.
pub fn parse_credential_key(value: &str) -> Result<String, String> {
    let segments: Vec<&str> = value.split('/').collect();
    if segments.len() != 2 {
        return Err(format!("credential key \"{value}\" must be \"<scope>/<id>\""));
    }
    credential_key(segments[0], segments[1])
}

/// `credentialKeyScope(key)`.
pub fn credential_key_scope(key: &str) -> &str {
    &key[..key.find('/').unwrap_or(key.len())]
}

/// `credentialKeyId(key)`.
pub fn credential_key_id(key: &str) -> &str {
    key.find('/').map_or(key, |at| &key[at + 1..])
}

/// `ApiKeyCheck`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiKeyCheck {
    Ok(String),
    /// `empty` or `illegalCharacters`.
    Rejected(&'static str),
}

/// `normalizeApiKey(raw)`: trim, then require printable ASCII without space.
pub fn normalize_api_key(raw: &str) -> ApiKeyCheck {
    let value = crate::plugins::mcp::wire::js_trim(raw);
    if value.is_empty() {
        return ApiKeyCheck::Rejected("empty");
    }
    if !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return ApiKeyCheck::Rejected("illegalCharacters");
    }
    ApiKeyCheck::Ok(value.to_owned())
}

/// `launchEnvironmentOf(ctx)`: the mounted snapshot, else the process environment.
pub fn launch_environment_of(ctx: &Context) -> Arc<Snapshot> {
    ctx.get::<Snapshot>(CONTEXT_KEY).unwrap_or_else(|| Arc::new(Snapshot::inherited()))
}

/// `resolveCredentialRef(ctx, ref)`: the mounted service is authoritative;
/// without one the launch environment answers, empty meaning absent.
pub async fn resolve_credential_ref(ctx: &Context, reference: &str) -> Result<Option<String>, String> {
    if let Some(credentials) = ctx.get::<Credentials>("credentials") {
        return Ok(credentials.resolve(reference).await?.map(|resolved| resolved.value));
    }
    let snapshot = launch_environment_of(ctx);
    Ok(snapshot.get(reference).map(|entry| entry.value.to_owned()).filter(|value| !value.is_empty()))
}

/// `credentialRefConfigured(ctx, ref)`.
pub async fn credential_ref_configured(ctx: &Context, reference: &str) -> Result<bool, String> {
    if let Some(credentials) = ctx.get::<Credentials>("credentials") {
        return Ok(credentials.describe(reference).await?.configured);
    }
    let snapshot = launch_environment_of(ctx);
    Ok(snapshot.get(reference).is_some_and(|entry| !entry.value.is_empty()))
}

/// The inherited-process value of a reference, if non-empty.
pub fn inherited_value(snapshot: &Snapshot, reference: &str) -> Option<String> {
    snapshot
        .get_from(reference, &[Source::Process])
        .map(|entry| entry.value.to_owned())
        .filter(|value| !value.is_empty())
}

/// `notifyUpdated(ref)`: contained fan-out of `credentials/reference-updated`.
pub fn notify_updated(ctx: &Context, reference: &str) {
    fan_out::<ReferenceUpdated>(ctx, reference);
}

/// `notifyRecordUpdated(key)`: contained fan-out of `credentials/record-updated`.
pub fn notify_record_updated(ctx: &Context, key: &str) {
    fan_out::<RecordUpdated>(ctx, key);
}

fn fan_out<E: Event<Listener = dyn Fn(&str) + Send + Sync>>(ctx: &Context, subject: &str) {
    for listener in ctx.listeners::<E>() {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(subject)));
        if let Err(payload) = outcome {
            ctx.warn(format!("credentials: a {} listener for \"{subject}\" failed", E::NAME));
            let text = payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            ctx.warn(text);
        }
    }
}

/// The credentials package runtimes by package name.
pub fn plugin(name: &str) -> Option<Arc<dyn crate::plugin_host::Plugin>> {
    match name {
        "@deepseek-ai/dsh-credentials-local" => Some(Arc::new(local::LocalCredentialsPlugin)),
        _ => None,
    }
}
