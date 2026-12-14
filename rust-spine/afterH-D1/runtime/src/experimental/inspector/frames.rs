//! `shared/bridge/messages/observation.ts` and `shared/bridge/messages/query/codec.ts`: the
//! versioned source lifecycle frames both carriers speak, the Worker control frames, and the
//! non-CDP query envelopes. Every parser checks the same fields in the same order and fails with
//! the original message; a parsed frame keeps exactly the validated fields.

use super::buffer::{InspectorRecordInput, SourceAppendFrame, SourceReplaceFrame, INSPECTOR_PROTOCOL_VERSION};
use super::client_codec::{
    parse_client_console_capability, parse_client_console_control_frame, parse_client_console_event_frame,
    parse_client_runtime_cancel_frame, parse_client_runtime_capability, parse_client_runtime_request_frame,
    parse_client_runtime_response_acknowledged_frame, parse_client_runtime_response_frame,
    parse_client_runtime_session_closed_frame, parse_client_source_request_frame, parse_client_source_response_frame,
    parse_client_source_session_closed_frame, parse_client_sources_capability, ClientConsoleEventFrame,
    ClientResponseFrame,
};
use super::json::{exact_keys, exact_object, inspector_id, is_json_value, wire_id};
use super::network_store::SourceDescriptor;
use serde_json::{json, Map, Value};

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// `JSON.stringify(value)` as interpolated into a message; an absent field prints `undefined`.
pub(super) fn js_text(value: Option<&Value>) -> String {
    value.map(Value::to_string).unwrap_or_else(|| "undefined".into())
}

/// JavaScript `string.length` (UTF-16 code units).
pub(super) fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text.slice(0, max)` in UTF-16 code units, never splitting a character.
pub(super) fn utf16_prefix(text: &str, max: usize) -> String {
    let mut units = 0;
    let mut out = String::new();
    for c in text.chars() {
        units += c.len_utf16();
        if units > max {
            break;
        }
        out.push(c);
    }
    out
}

/// `Number.isSafeInteger(value)`; JSON `1.0` is the integer 1, as in JavaScript.
pub(super) fn safe_integer(value: Option<&Value>) -> Option<i64> {
    let Value::Number(number) = value? else { return None };
    if let Some(i) = number.as_i64() {
        return (i.unsigned_abs() <= MAX_SAFE_INTEGER).then_some(i);
    }
    if let Some(u) = number.as_u64() {
        return (u <= MAX_SAFE_INTEGER).then_some(u as i64);
    }
    let f = number.as_f64()?;
    (f.is_finite() && f.fract() == 0.0 && f.abs() <= MAX_SAFE_INTEGER as f64).then_some(f as i64)
}

/// `typeof value === 'number' && Number.isFinite(value)`.
pub(super) fn finite_number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64).filter(|f| f.is_finite())
}

/// `value.v === INSPECTOR_PROTOCOL_VERSION`.
pub(super) fn is_version(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64) == Some(f64::from(INSPECTOR_PROTOCOL_VERSION))
}

/// `value.t === tag`.
pub(super) fn has_tag(map: &Map<String, Value>, tag: &str) -> bool {
    map.get("t").and_then(Value::as_str) == Some(tag)
}

/// `wireId(record[key], key)`.
pub(super) fn field_id(map: &Map<String, Value>, key: &str) -> Result<String, String> {
    wire_id(map.get(key).unwrap_or(&Value::Null), key)
}

/// Optional source protocols declared by one source generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceCapability {
    ClientRuntime { origin: String },
    ClientConsole,
    ClientSources,
}

impl SourceCapability {
    pub fn type_name(&self) -> &'static str {
        match self {
            SourceCapability::ClientRuntime { .. } => "client-runtime",
            SourceCapability::ClientConsole => "client-console",
            SourceCapability::ClientSources => "client-sources",
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            SourceCapability::ClientRuntime { origin } => json!({ "type": "client-runtime", "origin": origin }),
            other => json!({ "type": other.type_name() }),
        }
    }
}

/// `source/open`.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceOpenFrame {
    pub source: SourceDescriptor,
    pub capabilities: Vec<SourceCapability>,
    pub topics: Vec<String>,
}

/// `SourceToWorkerFrame`.
#[derive(Clone, Debug, PartialEq)]
pub enum SourceToWorkerFrame {
    Open(SourceOpenFrame),
    Replace(SourceReplaceFrame),
    Append(SourceAppendFrame),
    Close { source_id: String, generation: String },
    RuntimeResponse(ClientResponseFrame),
    ConsoleEvent(ClientConsoleEventFrame),
    SourcesResponse(ClientResponseFrame),
}

/// `parseSourceFrame`: one source frame received at a network boundary.
pub fn parse_source_frame(value: &Value, max_records: usize) -> Result<SourceToWorkerFrame, String> {
    let map = match value {
        Value::Object(map) if is_json_value(value) => map,
        _ => return Err("inspector protocol: source frame must be a lossless JSON object".into()),
    };
    if !is_version(map.get("v")) {
        return Err(format!("inspector protocol: unsupported version {}", js_text(map.get("v"))));
    }
    match map.get("t").and_then(Value::as_str) {
        Some("source/open") => parse_open(map).map(SourceToWorkerFrame::Open),
        Some("source/replace") => parse_records_frame(map, max_records, true),
        Some("source/append") => parse_records_frame(map, max_records, false),
        Some("source/close") => {
            exact_keys(map, &["v", "t", "sourceId", "generation"], "source/close frame")?;
            Ok(SourceToWorkerFrame::Close { source_id: source_id(map.get("sourceId"))?, generation: generation(map.get("generation"))? })
        }
        Some("client-runtime/response") => parse_client_runtime_response_frame(map).map(SourceToWorkerFrame::RuntimeResponse),
        Some("client-console/event") => parse_client_console_event_frame(map).map(SourceToWorkerFrame::ConsoleEvent),
        Some("client-sources/response") => parse_client_source_response_frame(map).map(SourceToWorkerFrame::SourcesResponse),
        _ => Err(format!("inspector protocol: unknown source frame {}", js_text(map.get("t")))),
    }
}

fn parse_open(value: &Map<String, Value>) -> Result<SourceOpenFrame, String> {
    exact_keys(value, &["v", "t", "source", "topics"], "source/open frame")?;
    let (Some(Value::Object(source)), Some(Value::Array(topics))) = (value.get("source"), value.get("topics")) else {
        return Err("inspector protocol: source/open needs source and topics".into());
    };
    exact_keys(source, &["sourceId", "generation", "kind", "label", "timeOriginMs", "capabilities"], "source descriptor")?;
    let kind = match source.get("kind").and_then(Value::as_str) {
        Some(kind @ ("host" | "client")) => kind,
        _ => return Err("inspector protocol: invalid source kind".into()),
    };
    let label = match source.get("label").and_then(Value::as_str) {
        Some(label) if (1..=256).contains(&utf16_len(label)) => label,
        _ => return Err("inspector protocol: source label must contain 1 to 256 characters".into()),
    };
    let Some(time_origin_ms) = finite_number(source.get("timeOriginMs")) else {
        return Err("inspector protocol: source timeOriginMs must be finite".into());
    };
    let Some(Value::Array(declared)) = source.get("capabilities") else {
        return Err("inspector protocol: source capabilities must be an array".into());
    };
    let capabilities = declared.iter().map(parse_source_capability).collect::<Result<Vec<_>, _>>()?;
    let mut seen: Vec<&str> = Vec::new();
    for capability in &capabilities {
        if seen.contains(&capability.type_name()) {
            return Err(format!("inspector protocol: source declares {} more than once", capability.type_name()));
        }
        seen.push(capability.type_name());
    }
    if kind != "client" && !capabilities.is_empty() {
        return Err("inspector protocol: Host sources cannot declare Client capabilities".into());
    }
    let topics = topics
        .iter()
        .map(|topic| match topic.as_str() {
            Some(topic) if (1..=128).contains(&utf16_len(topic)) => Ok(topic.to_string()),
            _ => Err("inspector protocol: every source topic must contain 1 to 128 characters".to_string()),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SourceOpenFrame {
        source: SourceDescriptor {
            source_id: source_id(source.get("sourceId"))?,
            generation: generation(source.get("generation"))?,
            kind: kind.into(),
            label: label.into(),
            time_origin_ms,
        },
        capabilities,
        topics,
    })
}

fn parse_source_capability(value: &Value) -> Result<SourceCapability, String> {
    let kind = value.as_object().and_then(|m| m.get("type")).and_then(Value::as_str);
    match kind {
        None => Err("inspector protocol: source capability must have a type".into()),
        Some("client-runtime") => parse_client_runtime_capability(value),
        Some("client-console") => parse_client_console_capability(value),
        Some("client-sources") => parse_client_sources_capability(value),
        Some(other) => Err(format!("inspector protocol: unknown source capability {}", Value::String(other.into()))),
    }
}

fn parse_records_frame(value: &Map<String, Value>, max_records: usize, replace: bool) -> Result<SourceToWorkerFrame, String> {
    if replace {
        exact_keys(value, &["v", "t", "sourceId", "generation", "nextSequence", "records"], "source/replace frame")?;
    } else {
        exact_keys(
            value,
            &["v", "t", "sourceId", "generation", "firstSequence", "droppedBefore", "records"],
            "source/append frame",
        )?;
    }
    let records = match value.get("records") {
        Some(Value::Array(records)) if records.len() <= max_records => records,
        _ => return Err(format!("inspector protocol: source batch exceeds {max_records} records")),
    };
    let records = records.iter().map(parse_record).collect::<Result<Vec<_>, _>>()?;
    let source_id = source_id(value.get("sourceId"))?;
    let generation = generation(value.get("generation"))?;
    if replace {
        let next_sequence = natural(value.get("nextSequence"), "nextSequence")?;
        return Ok(SourceToWorkerFrame::Replace(SourceReplaceFrame { source_id, generation, next_sequence, records }));
    }
    let first_sequence = natural(value.get("firstSequence"), "firstSequence")?;
    let dropped_before = natural(value.get("droppedBefore"), "droppedBefore")?;
    Ok(SourceToWorkerFrame::Append(SourceAppendFrame { source_id, generation, first_sequence, dropped_before, records }))
}

fn parse_record(value: &Value) -> Result<InspectorRecordInput, String> {
    const INVALID: &str = "inspector protocol: invalid observation record";
    let map = value.as_object().ok_or(INVALID)?;
    let monotonic_ms = finite_number(map.get("monotonicMs")).ok_or(INVALID)?;
    let topic = map.get("topic").and_then(Value::as_str).filter(|t| (1..=128).contains(&utf16_len(t))).ok_or(INVALID)?;
    let payload = map.get("payload").filter(|p| is_json_value(p)).ok_or(INVALID)?;
    exact_keys(map, &["monotonicMs", "topic", "payload"], "observation record")?;
    Ok(InspectorRecordInput { monotonic_ms, topic: topic.into(), payload: payload.clone() })
}

fn source_id(value: Option<&Value>) -> Result<String, String> {
    match value {
        Some(Value::String(text)) => inspector_id(text, "sourceId"),
        _ => Err("inspector protocol: sourceId must be a string".into()),
    }
}

fn generation(value: Option<&Value>) -> Result<String, String> {
    match value {
        Some(Value::String(text)) => inspector_id(text, "generation"),
        _ => Err("inspector protocol: generation must be a string".into()),
    }
}

fn natural(value: Option<&Value>, label: &str) -> Result<u64, String> {
    match safe_integer(value) {
        Some(n) if n >= 0 => Ok(n as u64),
        _ => Err(format!("inspector protocol: {label} must be a non-negative safe integer")),
    }
}

/// `parseWorkerSourceFrame`: what a source accepts from the Worker; returns the validated frame.
pub fn parse_worker_source_frame(value: &Value) -> Result<Value, String> {
    let map = match value {
        Value::Object(map) if is_json_value(value) && is_version(map.get("v")) && map.get("t").is_some_and(Value::is_string) => map,
        _ => return Err("inspector protocol: invalid Worker source frame".into()),
    };
    let tag = map.get("t").and_then(Value::as_str).unwrap_or("");
    match tag {
        "source/rejected" => {
            exact_keys(map, &["v", "t", "code", "message"], "source/rejected frame")?;
            let code_ok = matches!(map.get("code").and_then(Value::as_str), Some("invalid-frame" | "version-mismatch" | "unauthorized"));
            if !code_ok || !map.get("message").is_some_and(Value::is_string) {
                return Err("inspector protocol: invalid source/rejected frame".into());
            }
            return Ok(value.clone());
        }
        "client-runtime/request" => return parse_client_runtime_request_frame(map).map(|_| value.clone()),
        "client-runtime/cancel" => return parse_client_runtime_cancel_frame(map).map(|_| value.clone()),
        "client-runtime/response-acknowledged" => {
            return parse_client_runtime_response_acknowledged_frame(map).map(|_| value.clone())
        }
        "client-runtime/session-closed" => return parse_client_runtime_session_closed_frame(map).map(|_| value.clone()),
        "client-sources/request" => return parse_client_source_request_frame(map).map(|_| value.clone()),
        "client-sources/session-closed" => return parse_client_source_session_closed_frame(map).map(|_| value.clone()),
        "client-console/enable" | "client-console/disable" => {
            return parse_client_console_control_frame(map).map(|_| value.clone())
        }
        _ => {}
    }
    source_id(map.get("sourceId"))?;
    generation(map.get("generation"))?;
    match tag {
        "source/accepted" => exact_keys(map, &["v", "t", "sourceId", "generation"], "source/accepted frame")?,
        "source/append-acknowledged" => {
            exact_keys(map, &["v", "t", "sourceId", "generation", "nextSequence"], "source append acknowledgement")?;
            natural(map.get("nextSequence"), "nextSequence")?;
        }
        "source/resnapshot" if map.get("reason").is_some_and(Value::is_string) => {
            exact_keys(map, &["v", "t", "sourceId", "generation", "expectedSequence", "reason"], "source/resnapshot frame")?;
            natural(map.get("expectedSequence"), "expectedSequence")?;
        }
        _ => return Err(format!("inspector protocol: unknown Worker source frame {}", js_text(map.get("t")))),
    }
    Ok(value.clone())
}

/// `source/accepted`.
pub fn accepted_frame(source_id: &str, generation: &str) -> Value {
    json!({ "v": INSPECTOR_PROTOCOL_VERSION, "t": "source/accepted", "sourceId": source_id, "generation": generation })
}

/// `source/append-acknowledged`.
pub fn append_acknowledged_frame(source_id: &str, generation: &str, next_sequence: u64) -> Value {
    json!({
        "v": INSPECTOR_PROTOCOL_VERSION, "t": "source/append-acknowledged", "sourceId": source_id,
        "generation": generation, "nextSequence": next_sequence,
    })
}

/// `source/resnapshot`.
pub fn resnapshot_frame(source_id: &str, generation: &str, expected_sequence: u64, reason: &str) -> Value {
    json!({
        "v": INSPECTOR_PROTOCOL_VERSION, "t": "source/resnapshot", "sourceId": source_id, "generation": generation,
        "expectedSequence": expected_sequence, "reason": reason,
    })
}

/// `source/rejected`.
pub fn rejected_frame(code: &str, message: &str) -> Value {
    json!({ "v": INSPECTOR_PROTOCOL_VERSION, "t": "source/rejected", "code": code, "message": message })
}

// ---- query/codec.ts ----

/// `InspectorQueryFrameIdentity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryIdentity {
    pub source_id: String,
    pub generation: String,
    pub request_id: String,
}

/// `isInspectorQueryRequestEnvelope`.
pub fn is_query_request_envelope(value: &Value) -> bool {
    value.as_object().is_some_and(|map| has_tag(map, "query/request"))
}

/// `parseInspectorQueryRequestFrame`; the only operation is `cordis-tree/get`.
pub fn parse_query_request_frame(value: &Value) -> Result<(QueryIdentity, String), String> {
    let record = exact_object(value, &["v", "t", "sourceId", "generation", "requestId", "query"], "query request")?;
    if !is_version(record.get("v")) || !has_tag(record, "query/request") {
        return Err("inspector protocol: invalid query request envelope".into());
    }
    let identity = QueryIdentity {
        source_id: field_id(record, "sourceId")?,
        generation: field_id(record, "generation")?,
        request_id: field_id(record, "requestId")?,
    };
    let query = exact_object(record.get("query").unwrap_or(&Value::Null), &["op"], "Inspector query")?;
    if query.get("op").and_then(Value::as_str) != Some("cordis-tree/get") {
        return Err(format!("inspector protocol: unknown query operation {}", js_text(query.get("op"))));
    }
    Ok((identity, "cordis-tree/get".into()))
}

/// `parseInspectorQueryFrameIdentity`: correlation fields of a malformed request.
pub fn parse_query_frame_identity(value: &Value) -> Result<QueryIdentity, String> {
    let map = match value.as_object() {
        Some(map) if is_version(map.get("v")) && has_tag(map, "query/request") => map,
        _ => return Err("inspector protocol: invalid query request envelope".into()),
    };
    Ok(QueryIdentity {
        source_id: field_id(map, "sourceId")?,
        generation: field_id(map, "generation")?,
        request_id: field_id(map, "requestId")?,
    })
}

/// `query/response` with a successful result.
pub fn query_success_frame(identity: &QueryIdentity, result: Value) -> Value {
    json!({
        "v": INSPECTOR_PROTOCOL_VERSION, "t": "query/response", "sourceId": identity.source_id,
        "generation": identity.generation, "requestId": identity.request_id, "outcome": { "ok": true, "result": result },
    })
}

/// `query/response` with a failure (`invalid-request`, `stale-source`, `result-too-large`,
/// `internal-error`).
pub fn query_failure_frame(identity: &QueryIdentity, code: &str, message: &str) -> Value {
    json!({
        "v": INSPECTOR_PROTOCOL_VERSION, "t": "query/response", "sourceId": identity.source_id,
        "generation": identity.generation, "requestId": identity.request_id,
        "outcome": { "ok": false, "error": { "code": code, "message": message } },
    })
}
