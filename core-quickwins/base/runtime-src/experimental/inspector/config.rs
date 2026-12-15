//! `resolveInspectorOptions` (`host/bridge/controller.ts`) and the package `Config` schema
//! (`src/index.ts`): the same keys, defaults and validation messages.

use super::buffer::max_state_payload_bytes;
use serde_json::{Map, Value};

pub const DEFAULT_HOST: &str = "127.0.0.1";
/// The plugin schema's default; the library resolver's default is 0 (OS-assigned).
pub const PLUGIN_DEFAULT_PORT: u64 = 9_230;

/// Partial caller options (`InspectorOptions`); `None` takes the library default.
#[derive(Clone, Debug, Default)]
pub struct InspectorOptions {
    pub host: Option<String>,
    pub port: Option<u64>,
    pub client_origins: Option<Vec<String>>,
    pub capture_fetch: Option<bool>,
    pub max_request_body_bytes: Option<u64>,
    pub max_response_body_bytes: Option<u64>,
    pub max_body_chunk_bytes: Option<u64>,
    pub max_journal_bytes: Option<u64>,
    pub max_retained_requests: Option<u64>,
    pub max_source_frame_bytes: Option<u64>,
    pub max_source_records_per_frame: Option<u64>,
    pub max_queued_records: Option<u64>,
    pub max_queued_bytes: Option<u64>,
    pub startup_timeout_ms: Option<u64>,
    pub stop_timeout_ms: Option<u64>,
    pub client_reconnect_base_ms: Option<u64>,
    pub client_reconnect_max_ms: Option<u64>,
    pub client_runtime_timeout_ms: Option<u64>,
    pub query_timeout_ms: Option<u64>,
    pub max_client_runtime_objects: Option<u64>,
    pub max_client_runtime_properties: Option<u64>,
    pub max_client_source_bytes: Option<u64>,
    pub max_cordis_nodes: Option<u64>,
    pub max_disconnected_cordis_trees: Option<u64>,
    /// Port-only: directory holding the built DevTools frontend (`lib/devtools`).
    pub devtools_assets_dir: Option<std::path::PathBuf>,
    /// Port-only: serialized bytes one CDP connection may have queued for its socket before
    /// the hub disconnects it (the original `ws` queue had no bound).
    pub max_session_outbound_bytes: Option<u64>,
}

/// Fully resolved options (`InspectorSpec`).
#[derive(Clone, Debug, PartialEq)]
pub struct InspectorSpec {
    pub host: String,
    pub port: u64,
    pub client_origins: Vec<String>,
    pub capture_fetch: bool,
    pub max_request_body_bytes: u64,
    pub max_response_body_bytes: u64,
    pub max_body_chunk_bytes: u64,
    pub max_journal_bytes: u64,
    pub max_retained_requests: u64,
    pub max_source_frame_bytes: u64,
    pub max_source_records_per_frame: u64,
    pub max_queued_records: u64,
    pub max_queued_bytes: u64,
    pub startup_timeout_ms: u64,
    pub stop_timeout_ms: u64,
    pub client_reconnect_base_ms: u64,
    pub client_reconnect_max_ms: u64,
    pub client_runtime_timeout_ms: u64,
    pub query_timeout_ms: u64,
    pub max_client_runtime_objects: u64,
    pub max_client_runtime_properties: u64,
    pub max_client_source_bytes: u64,
    pub max_cordis_nodes: u64,
    pub max_disconnected_cordis_trees: u64,
    pub devtools_assets_dir: Option<std::path::PathBuf>,
    pub max_session_outbound_bytes: u64,
}

const MIB: u64 = 1024 * 1024;
/// `Number.MAX_SAFE_INTEGER`.
const MAX_SAFE: u64 = 9_007_199_254_740_991;

fn natural(value: u64, name: &str, zero: bool) -> Result<u64, String> {
    if value > MAX_SAFE || value < u64::from(!zero) {
        let kind = if zero { "a non-negative" } else { "a positive" };
        return Err(format!("inspector: {name} must be {kind} safe integer"));
    }
    Ok(value)
}

/// `resolveInspectorOptions`.
pub fn resolve_inspector_options(options: &InspectorOptions) -> Result<InspectorSpec, String> {
    let o = options;
    let host = o.host.clone().unwrap_or_else(|| DEFAULT_HOST.into());
    if host != DEFAULT_HOST {
        // The TypeScript type admits only the literal; the Worker accepts only loopback.
        return Err("inspector: host must be 127.0.0.1".into());
    }
    let n = |value: Option<u64>, default: u64, name: &str| natural(value.unwrap_or(default), name, false);
    let mut spec = InspectorSpec {
        host,
        port: natural(o.port.unwrap_or(0), "port", true)?,
        client_origins: o.client_origins.clone().unwrap_or_default(),
        capture_fetch: o.capture_fetch.unwrap_or(true),
        max_request_body_bytes: n(o.max_request_body_bytes, 8 * MIB, "maxRequestBodyBytes")?,
        max_response_body_bytes: n(o.max_response_body_bytes, 32 * MIB, "maxResponseBodyBytes")?,
        max_body_chunk_bytes: n(o.max_body_chunk_bytes, 48 * 1024, "maxBodyChunkBytes")?,
        max_journal_bytes: n(o.max_journal_bytes, 256 * MIB, "maxJournalBytes")?,
        max_retained_requests: n(o.max_retained_requests, 2_000, "maxRetainedRequests")?,
        max_source_frame_bytes: n(o.max_source_frame_bytes, 128 * 1024, "maxSourceFrameBytes")?,
        max_source_records_per_frame: n(o.max_source_records_per_frame, 128, "maxSourceRecordsPerFrame")?,
        max_queued_records: n(o.max_queued_records, 2_048, "maxQueuedRecords")?,
        max_queued_bytes: n(o.max_queued_bytes, 16 * MIB, "maxQueuedBytes")?,
        startup_timeout_ms: n(o.startup_timeout_ms, 10_000, "startupTimeoutMs")?,
        stop_timeout_ms: n(o.stop_timeout_ms, 5_000, "stopTimeoutMs")?,
        client_reconnect_base_ms: n(o.client_reconnect_base_ms, 250, "clientReconnectBaseMs")?,
        client_reconnect_max_ms: n(o.client_reconnect_max_ms, 5_000, "clientReconnectMaxMs")?,
        client_runtime_timeout_ms: n(o.client_runtime_timeout_ms, 30_000, "clientRuntimeTimeoutMs")?,
        query_timeout_ms: n(o.query_timeout_ms, 10_000, "queryTimeoutMs")?,
        max_client_runtime_objects: n(o.max_client_runtime_objects, 10_000, "maxClientRuntimeObjects")?,
        max_client_runtime_properties: n(o.max_client_runtime_properties, 2_000, "maxClientRuntimeProperties")?,
        max_client_source_bytes: n(o.max_client_source_bytes, 8 * MIB, "maxClientSourceBytes")?,
        max_cordis_nodes: n(o.max_cordis_nodes, 2_048, "maxCordisNodes")?,
        max_disconnected_cordis_trees: natural(
            o.max_disconnected_cordis_trees.unwrap_or(8),
            "maxDisconnectedCordisTrees",
            true,
        )?,
        devtools_assets_dir: o.devtools_assets_dir.clone(),
        max_session_outbound_bytes: 0,
    };
    let largest_body_reply = encoded_body_reply_bytes(&spec);
    spec.max_session_outbound_bytes = n(
        o.max_session_outbound_bytes,
        largest_body_reply.saturating_add(4 * spec.max_source_frame_bytes).saturating_add(16 * MIB).min(MAX_SAFE),
        "maxSessionOutboundBytes",
    )?;
    // One queued entry costs its bytes plus the writer's per-entry charge.
    if spec.max_session_outbound_bytes < largest_body_reply.saturating_add(OUTBOUND_ENTRY_CHARGE) {
        return Err("inspector: maxSessionOutboundBytes cannot carry one body reply".into());
    }
    if spec.max_session_outbound_bytes < spec.max_source_frame_bytes.saturating_add(OUTBOUND_ENTRY_CHARGE) {
        return Err("inspector: maxSessionOutboundBytes cannot carry one source frame".into());
    }
    if spec.port > 65_535 {
        return Err("inspector: port must not exceed 65535".into());
    }
    let largest_encoded_chunk = spec.max_body_chunk_bytes.div_ceil(3) * 4 + 4_096;
    if largest_encoded_chunk > spec.max_source_frame_bytes {
        return Err("inspector: maxSourceFrameBytes cannot carry one base64 body chunk".into());
    }
    if max_state_payload_bytes(spec.max_source_frame_bytes) <= 0 {
        return Err("inspector: maxSourceFrameBytes cannot carry a Cordis tree snapshot".into());
    }
    if spec.client_reconnect_max_ms < spec.client_reconnect_base_ms {
        return Err("inspector: clientReconnectMaxMs must be at least clientReconnectBaseMs".into());
    }
    for origin in &spec.client_origins {
        if canonical_origin(origin).as_deref() != Some(origin.as_str()) {
            return Err(format!("inspector: client origin must be canonical: {origin}"));
        }
    }
    Ok(spec)
}

/// Bytes the session writer charges per queued entry on top of its payload.
pub const OUTBOUND_ENTRY_CHARGE: u64 = 64;

/// The largest single body reply plus envelope room: `getResponseBody` carries base64 (4/3),
/// `getRequestPostData` carries lossy UTF-8 inside a JSON string, where escaping can spend
/// six bytes (`\u0000`) per retained byte.
pub fn encoded_body_reply_bytes(spec: &InspectorSpec) -> u64 {
    let response = spec.max_response_body_bytes.div_ceil(3).saturating_mul(4);
    let request = spec.max_request_body_bytes.saturating_mul(6);
    response.max(request).saturating_add(4_096)
}

/// `new URL(origin).origin`, or `None` when the URL is invalid or opaque.
pub fn canonical_origin(text: &str) -> Option<String> {
    let url = url::Url::parse(text).ok()?;
    match url.origin() {
        url::Origin::Tuple(..) => Some(url.origin().ascii_serialization()),
        url::Origin::Opaque(_) => None,
    }
}

/// The package `Config` schema: `host` is the constant `127.0.0.1`, `port` a natural up to 65535
/// defaulting to 9230, limits are naturals >= 1 (`maxDisconnectedCordisTrees` >= 0). Keys outside
/// the schema are ignored, as Schemastery objects do. The result then passes the resolver.
pub fn parse_plugin_config(config: &Value) -> Result<InspectorSpec, String> {
    resolve_inspector_options(&plugin_options(config)?)
}

/// The plugin schema's options before resolution (what the host entry starts the hub with).
pub fn plugin_options(config: &Value) -> Result<InspectorOptions, String> {
    let empty = Map::new();
    let map = match config {
        Value::Object(map) => map,
        Value::Null => &empty,
        _ => return Err("inspector: config must be an object".into()),
    };
    let mut o = InspectorOptions::default();
    if let Some(value) = map.get("host") {
        if value.as_str() != Some(DEFAULT_HOST) {
            return Err("inspector: host must be 127.0.0.1".into());
        }
        o.host = Some(DEFAULT_HOST.into());
    }
    let port = schema_natural(map, "port", 0)?.unwrap_or(PLUGIN_DEFAULT_PORT);
    if port > 65_535 {
        return Err("inspector: port must not exceed 65535".into());
    }
    o.port = Some(port);
    if let Some(value) = map.get("clientOrigins") {
        let items = value.as_array().ok_or("inspector: clientOrigins must be an array")?;
        let mut origins = Vec::new();
        for item in items {
            origins.push(item.as_str().ok_or("inspector: clientOrigins must contain strings")?.to_string());
        }
        o.client_origins = Some(origins);
    }
    if let Some(value) = map.get("captureFetch") {
        o.capture_fetch = Some(value.as_bool().ok_or("inspector: captureFetch must be a boolean")?);
    }
    let slots: [(&str, &mut Option<u64>); 20] = [
        ("maxRequestBodyBytes", &mut o.max_request_body_bytes),
        ("maxResponseBodyBytes", &mut o.max_response_body_bytes),
        ("maxBodyChunkBytes", &mut o.max_body_chunk_bytes),
        ("maxJournalBytes", &mut o.max_journal_bytes),
        ("maxRetainedRequests", &mut o.max_retained_requests),
        ("maxSourceFrameBytes", &mut o.max_source_frame_bytes),
        ("maxSourceRecordsPerFrame", &mut o.max_source_records_per_frame),
        ("maxQueuedRecords", &mut o.max_queued_records),
        ("maxQueuedBytes", &mut o.max_queued_bytes),
        ("startupTimeoutMs", &mut o.startup_timeout_ms),
        ("stopTimeoutMs", &mut o.stop_timeout_ms),
        ("clientReconnectBaseMs", &mut o.client_reconnect_base_ms),
        ("clientReconnectMaxMs", &mut o.client_reconnect_max_ms),
        ("clientRuntimeTimeoutMs", &mut o.client_runtime_timeout_ms),
        ("queryTimeoutMs", &mut o.query_timeout_ms),
        ("maxClientRuntimeObjects", &mut o.max_client_runtime_objects),
        ("maxClientRuntimeProperties", &mut o.max_client_runtime_properties),
        ("maxClientSourceBytes", &mut o.max_client_source_bytes),
        ("maxCordisNodes", &mut o.max_cordis_nodes),
        ("maxDisconnectedCordisTrees", &mut o.max_disconnected_cordis_trees),
    ];
    for (key, slot) in slots {
        let min = u64::from(key != "maxDisconnectedCordisTrees");
        *slot = schema_natural(map, key, min)?;
    }
    Ok(o)
}

fn schema_natural(map: &Map<String, Value>, key: &str, min: u64) -> Result<Option<u64>, String> {
    let Some(value) = map.get(key) else { return Ok(None) };
    let parsed = value.as_u64().or_else(|| {
        let f = value.as_f64()?;
        (f >= 0.0 && f.fract() == 0.0 && f <= MAX_SAFE as f64).then_some(f as u64)
    });
    let parsed = parsed.filter(|n| *n <= MAX_SAFE);
    match parsed {
        Some(n) if n >= min => Ok(Some(n)),
        _ => Err(format!("inspector: {key} must be a natural number of at least {min}")),
    }
}
