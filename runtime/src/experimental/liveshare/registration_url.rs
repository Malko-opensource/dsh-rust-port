//! Port of `src/owner-gateway/registration-url.ts`: the registration handshake one share is published
//! with.

use serde_json::Value;

use super::relay_url::relay_endpoint;
use crate::experimental::liveshare_protocol::{LIVESHARE_CAPABILITIES, LIVESHARE_PROTOCOL_VERSION};

/// Build the WebSocket URL one share registers with, from a `TunnelShareSpec` value (as accepted by
/// `parse_tunnel_worker_command`). Errors are the original's thrown messages.
pub fn registration_url(spec: &Value) -> Result<url::Url, String> {
    let text = |key: &str| spec.get(key).and_then(Value::as_str);
    let present = |key: &str| text(key).filter(|v| !v.is_empty());
    let relay = relay_endpoint(text("relay").unwrap_or_default())?;
    let base =
        url::Url::parse(&relay.origin).map_err(|e| format!("TypeError: Invalid URL ({e})"))?;
    let mut url = base
        .join(&format!("{}/__tunnel_gateway__", relay.base_path))
        .map_err(|e| format!("TypeError: Invalid URL ({e})"))?;
    let scheme = if url.scheme() == "https" { "wss" } else { "ws" };
    // http(s) → ws(s) stays inside the special schemes, which `set_scheme` permits.
    let _ = url.set_scheme(scheme);
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut set = |pairs: &mut Vec<(String, String)>, key: &str, value: &str| {
        pairs.retain(|(k, _)| k != key);
        pairs.push((key.to_owned(), value.to_owned()));
    };
    for key in [
        "shareId",
        "sessionId",
        "sessionTitle",
        "accessMode",
        "ownerDisplayName",
    ] {
        set(&mut pairs, key, text(key).unwrap_or("undefined"));
    }
    if let Some(version) = present("dshVersion") {
        set(&mut pairs, "dshVersion", version);
    }
    if let Some(platform) = text("platform") {
        set(&mut pairs, "platform", platform);
    }
    if let Some(instance) = present("ownerInstanceId") {
        set(&mut pairs, "ownerInstanceId", instance);
    }
    set(
        &mut pairs,
        "protocolVersion",
        &LIVESHARE_PROTOCOL_VERSION.to_string(),
    );
    set(
        &mut pairs,
        "capabilities",
        &LIVESHARE_CAPABILITIES.join(","),
    );
    if spec.get("allowsFork") == Some(&Value::Bool(true)) {
        set(&mut pairs, "allowsFork", "1");
    }
    if let Some(mode) = text("sessionMode") {
        set(&mut pairs, "sessionMode", mode);
    }
    if let Some(provider) = present("ownerProviderId") {
        set(&mut pairs, "ownerProviderId", provider);
    }
    if let Some(tenant) = present("ownerTenantId") {
        set(&mut pairs, "ownerTenantId", tenant);
    }
    for subject in spec
        .get("allowedSubjectIds")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        pairs.push((
            "allowedSubjectId".into(),
            subject.as_str().unwrap_or_default().to_owned(),
        ));
    }
    if let Some(expires_at) = present("expiresAt") {
        set(&mut pairs, "expiresAt", expires_at);
    }
    url.query_pairs_mut().clear().extend_pairs(pairs);
    Ok(url)
}
