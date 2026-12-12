//! Adapter for the product's `experimental::liveshare_protocol::identity`, used only by this
//! comparison (string-valued triples; the original's `String(x)` coercion of other values is not
//! part of the product API).
#![forbid(unsafe_code)]
#![allow(dead_code)]
use serde_json::{json, Value};

#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/liveshare_protocol/identity.rs"]
mod identity;

use identity::{HasIdentity, IdentityTriple};

fn triple(value: &Value) -> Result<IdentityTriple, String> {
    let field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("{key} is not a string"))
    };
    Ok(IdentityTriple {
        provider_id: field("providerId")?,
        tenant_id: field("tenantId")?,
        subject_id: field("subjectId")?,
    })
}

/// The input object with its tenant replaced as the product reports it (other keys kept).
fn rebuilt(input: &Value, result: Option<IdentityTriple>) -> Option<Value> {
    let result = result?;
    let mut out = input.as_object()?.clone();
    out.insert("tenantId".into(), result.tenant_id().into());
    Some(Value::Object(out))
}

pub fn identity_key_of(identity: serde_json::Value) -> Result<String, String> {
    Ok(identity::identity_key_of(&triple(&identity)?))
}

pub fn identity_from_key(key: String) -> Result<Option<serde_json::Value>, String> {
    Ok(identity::identity_from_key(&key).map(|t| {
        json!({ "providerId": t.provider_id, "tenantId": t.tenant_id, "subjectId": t.subject_id })
    }))
}

pub fn normalize_identity(
    identity: serde_json::Value,
    tenant_fallback: Option<String>,
) -> Result<Option<serde_json::Value>, String> {
    let fallback = tenant_fallback.unwrap_or_else(|| identity::IDENTITY_TENANT_PLACEHOLDER.into());
    Ok(rebuilt(&identity, identity::normalize_identity(&triple(&identity)?, &fallback)))
}

pub fn require_identity_tenant(
    identity: serde_json::Value,
) -> Result<Option<serde_json::Value>, String> {
    Ok(rebuilt(&identity, identity::require_identity_tenant(&triple(&identity)?)))
}
