//! Port of `packages/experimental/liveshare-protocol/src/tunnel-protocol.ts`: IPC frames between the
//! owner host plugin and its tunnel worker, plus the Relay wire frames.
//!
//! Frames are held JSON ([`JsJson`]) objects built in the original's key order, so a frame this
//! port accepts serializes to the bytes the original sends, lone surrogates and `Infinity`
//! included. `None` stands for the original's `undefined`. Opaque fields (`body`, unknown share
//! fields copied by `add-share`) are carried unchanged at any depth.

use serde_json::{Map, Value};

use super::js_json::{deep_clone, deep_clone_map, is_js_string, js_str, JsJson};

use super::js_date::is_finite_date;

/// Relay wire version; Host/worker IPC ships together and is not negotiated by this number.
pub const LIVESHARE_PROTOCOL_VERSION: u32 = 1;

/// Optional behaviors this build offers the Relay, beyond the frames themselves.
pub const LIVESHARE_CAPABILITIES: [&str; 10] = [
    "session-mode",
    "fork",
    "acl-subjects",
    "expiry",
    "owner-credential",
    "scoped-rpc-response",
    "unsupported-frame-refusal",
    "share-access-state",
    "actor-credential",
    "direct-connection",
];

/// Operating systems an owner may report at registration.
pub const LIVESHARE_OWNER_PLATFORMS: [&str; 3] = ["macos", "windows", "linux"];

/// `WebSocket.OPEN`, restated so the protocol carries no socket dependency.
pub const SOCKET_OPEN: u16 = 1;

/// The part of a socket [`send_frame`] needs.
pub trait FrameSocket {
    fn ready_state(&self) -> u16;
    fn send(&mut self, data: String);
}

/// Send one frame when the socket is open (`JSON.stringify(frame)`, with JavaScript number
/// semantics: integers past 2^53 round to a double, floats print as `Number#toString`). `Err` is
/// `String(error)` for the `RangeError` V8's stringify throws, before anything is sent (see
/// `js_json::stringify_overflows`).
pub fn send_frame(socket: &mut dyn FrameSocket, frame: &JsJson) -> Result<(), String> {
    if socket.ready_state() == SOCKET_OPEN {
        if super::js_json::stringify_overflows(frame, false) {
            return Err(format!("RangeError: {}", super::js_json::STACK_OVERFLOW));
        }
        socket.send(super::js_json::stringify(frame));
    }
    Ok(())
}

/// Decode one WebSocket data frame (`Buffer.toString('utf8')`: invalid bytes become U+FFFD).
pub fn raw_text(chunks: &[&[u8]]) -> String {
    let bytes: Vec<u8> = chunks.concat();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Routing fields an opaque viewer request carries, for logging only: `(op, streamId)`. `op` is
/// held text, unchanged as the original returns it (a lone unit stays; a console writing UTF-8
/// prints it as U+FFFD).
pub fn viewer_request_fields(body: &JsJson) -> (String, String) {
    let (Value::Object(_) | Value::Array(_)) = body.as_held() else {
        return ("unknown".into(), "-".into());
    };
    let id = body.get("id");
    let infinite = id.and_then(super::js_json::infinity);
    let op = match body.get("op") {
        Some(op) if is_js_string(op) => js_str(op).unwrap_or_default().to_owned(),
        _ => "unknown".into(),
    };
    let stream_id = match (id, infinite) {
        (_, Some(n)) => super::number_text(n),
        (Some(Value::Number(id)), None) => js_number_string(id),
        _ => "-".into(),
    };
    (op, stream_id)
}

/// Parse one gateway-to-Relay frame; unknown or malformed frames are dropped.
pub fn parse_gateway_frame(text: &str) -> Option<JsJson> {
    // Every early return drops the parsed frame through `JsJson`, without recursion.
    let (mut value, id) = decode_frame_envelope(text)?;
    if value.get("type").and_then(js_str) != Some("share-rpc-res") {
        return None;
    }
    let status = http_status(value.get("status"))?;
    let mut frame = JsJson::from_held(Value::Object(Map::new()));
    let out = frame.held_mut().as_object_mut().expect("an object");
    out.insert("type".into(), "share-rpc-res".into());
    out.insert("id".into(), id.into());
    out.insert("status".into(), status.into());
    let body = value
        .held_mut()
        .as_object_mut()
        .and_then(|record| record.shift_remove("body"));
    if let Some(body) = body {
        out.insert("body".into(), body);
    }
    Some(frame)
}

/// Parse one Relay-to-gateway frame; unknown or malformed frames are dropped.
pub fn parse_relay_frame(text: &str) -> Option<JsJson> {
    let value = super::js_json::parse(text)?;
    parse_relay_value(&value)
}

fn parse_relay_value(value: &Value) -> Option<JsJson> {
    if let Some(state) = share_access_state(value) {
        return Some(JsJson::from_held(state));
    }
    let (frame, id) = frame_envelope(value)?;
    match frame.get("type").and_then(js_str) {
        Some("share-rpc") => {
            let body = frame.get("body")?;
            let actor = frame
                .get("actor")
                .filter(|actor| is_share_rpc_actor(actor))?;
            let mut out = Map::new();
            out.insert("type".into(), "share-rpc".into());
            out.insert("id".into(), id.into());
            out.insert("body".into(), deep_clone(body));
            out.insert("actor".into(), deep_clone(actor));
            Some(JsJson::from_held(Value::Object(out)))
        }
        Some("share-rpc-cancel") => {
            let mut out = Map::new();
            out.insert("type".into(), "share-rpc-cancel".into());
            out.insert("id".into(), id.into());
            Some(JsJson::from_held(Value::Object(out)))
        }
        _ => None,
    }
}

/// The refusal this build answers with when it reads a frame it cannot serve.
pub fn unsupported_frame_refusal(text: &str) -> Option<JsJson> {
    // `JSON.parse` has no nesting limit: the iterative reader takes any depth, keeps lone
    // surrogates and reads an out-of-range number such as `1e400` without refusing the frame.
    let value = super::js_json::parse(text)?;
    if parse_relay_value(&value).is_some() {
        return None;
    }
    let (frame, id) = frame_envelope(&value)?;
    let (status, error) = match frame.get("type").and_then(js_str) {
        Some("share-rpc") => (400, "invalid-request"),
        Some("share-rpc-res" | "share-rpc-cancel") => return None,
        Some(kind) if !kind.is_empty() => (501, "unsupported-frame"),
        _ => return None,
    };
    let mut body = Map::new();
    body.insert("error".into(), error.into());
    let mut out = Map::new();
    out.insert("type".into(), "share-rpc-res".into());
    out.insert("id".into(), id.into());
    out.insert("status".into(), status.into());
    out.insert("body".into(), Value::Object(body));
    Some(JsJson::from_held(Value::Object(out)))
}

/// The share one rejected IPC command names, so its host learns the command was refused.
/// The id is held text, as the command carried it.
pub fn rejected_command_share_id(value: &JsJson) -> Option<String> {
    let record = value.as_object()?;
    if let Some(id) = record.get("shareId").and_then(js_str) {
        if !id.is_empty() {
            return Some(id.to_owned());
        }
    }
    match record
        .get("share")
        .and_then(Value::as_object)?
        .get("shareId")
        .and_then(js_str)
    {
        Some(id) if !id.is_empty() => Some(id.to_owned()),
        _ => None,
    }
}

/// Parse one host-to-worker IPC command; unknown or malformed commands are dropped.
pub fn parse_tunnel_worker_command(value: &JsJson) -> Option<JsJson> {
    let record = value.as_object()?;
    let mut out = Map::new();
    match record.get("type").and_then(js_str)? {
        "shutdown" => {
            out.insert("type".into(), "shutdown".into());
        }
        "remove-share" => {
            let share_id = non_empty_string(record.get("shareId"))?;
            out.insert("type".into(), "remove-share".into());
            out.insert("shareId".into(), share_id.into());
        }
        "add-share" => {
            let token = record
                .get("registrationToken")
                .filter(|t| is_registration_token(t))?;
            let share = record.get("share").filter(|s| is_tunnel_share_spec(s))?;
            let mut share = deep_clone_map(share.as_object()?);
            if !share.contains_key("connection") {
                let mut connection = Map::new();
                connection.insert("mode".into(), "relay".into());
                share.insert("connection".into(), Value::Object(connection));
            }
            out.insert("type".into(), "add-share".into());
            out.insert("registrationToken".into(), deep_clone(token));
            out.insert("share".into(), Value::Object(share));
        }
        "share-rpc-response" => {
            let identity = tunnel_request_identity(record)?;
            let status = http_status(record.get("status"))?;
            out.insert("type".into(), "share-rpc-response".into());
            identity.write(&mut out);
            out.insert("status".into(), status.into());
            if let Some(body) = record.get("body") {
                out.insert("body".into(), deep_clone(body));
            }
        }
        _ => return None,
    }
    Some(JsJson::from_held(Value::Object(out)))
}

/// Parse one worker-to-host IPC event; unknown or malformed events are dropped.
pub fn parse_tunnel_worker_event(value: &JsJson) -> Option<JsJson> {
    let record = value.as_object()?;
    let mut out = Map::new();
    match record.get("type").and_then(js_str)? {
        "ready" => {
            out.insert("type".into(), "ready".into());
        }
        kind @ ("share-connected" | "share-closed") => {
            let (token, share_id) = tunnel_registration_identity(record)?;
            out.insert("type".into(), kind.into());
            out.insert("registrationToken".into(), token.into());
            out.insert("shareId".into(), share_id.into());
        }
        "share-access-state" => {
            let state = share_access_state(value)?;
            let (token, share_id) = tunnel_registration_identity(record)?;
            out = match state {
                Value::Object(state) => state,
                _ => return None,
            };
            out.insert("registrationToken".into(), token.into());
            out.insert("shareId".into(), share_id.into());
        }
        "share-error" => {
            let (token, share_id) = tunnel_registration_identity(record)?;
            let message = record.get("message").and_then(js_str)?;
            let stopped = match record.get("reconnectStopped") {
                None => false,
                Some(Value::Bool(true)) => true,
                Some(_) => return None,
            };
            out.insert("type".into(), "share-error".into());
            out.insert("registrationToken".into(), token.into());
            out.insert("shareId".into(), share_id.into());
            out.insert("message".into(), message.into());
            if stopped {
                out.insert("reconnectStopped".into(), true.into());
            }
        }
        "share-rpc-cancel" => {
            let identity = tunnel_request_identity(record)?;
            out.insert("type".into(), "share-rpc-cancel".into());
            identity.write(&mut out);
        }
        "share-rpc-request" => {
            let identity = tunnel_request_identity(record)?;
            let body = record.get("body")?;
            let actor = record.get("actor").filter(|a| is_share_rpc_actor(a))?;
            out.insert("type".into(), "share-rpc-request".into());
            identity.write(&mut out);
            out.insert("body".into(), deep_clone(body));
            out.insert("actor".into(), deep_clone(actor));
        }
        _ => return None,
    }
    Some(JsJson::from_held(Value::Object(out)))
}

/// Validate a committed Relay authority snapshot at wire, IPC, or authenticated HTTP ingress.
pub fn parse_share_access_state(value: &JsJson) -> Option<JsJson> {
    share_access_state(value).map(JsJson::from_held)
}

fn share_access_state(value: &Value) -> Option<Value> {
    let record = value.as_object()?;
    if record.get("type").and_then(js_str) != Some("share-access-state") {
        return None;
    }
    let version = safe_integer(record.get("version")).filter(|v| *v >= 0)?;
    let access_mode = record
        .get("accessMode")
        .and_then(js_str)
        .filter(|m| *m == "open" || *m == "selected")?;
    let subjects = record
        .get("allowedSubjectIds")
        .filter(|v| is_subject_ids(v))?;
    let session_mode = record
        .get("sessionMode")
        .and_then(js_str)
        .filter(|m| *m == "view" || *m == "write")?;
    let allows_fork = record.get("allowsFork");
    if allows_fork.is_some_and(|v| !v.is_boolean()) {
        return None;
    }
    let expires_at = record.get("expiresAt");
    if expires_at.is_some_and(|v| !js_str(v).is_some_and(is_finite_date)) {
        return None;
    }
    let mut out = Map::new();
    out.insert("type".into(), "share-access-state".into());
    out.insert("version".into(), version.into());
    out.insert("accessMode".into(), access_mode.into());
    out.insert("allowedSubjectIds".into(), deep_clone(subjects));
    out.insert("sessionMode".into(), session_mode.into());
    if let Some(fork) = allows_fork {
        out.insert("allowsFork".into(), fork.clone());
    }
    if let Some(expires_at) = expires_at {
        out.insert("expiresAt".into(), expires_at.clone());
    }
    Some(Value::Object(out))
}

struct RequestIdentity {
    registration_token: String,
    token: String,
    id: i64,
    share_id: String,
}

impl RequestIdentity {
    fn write(self, out: &mut Map<String, Value>) {
        out.insert("registrationToken".into(), self.registration_token.into());
        out.insert("token".into(), self.token.into());
        out.insert("id".into(), self.id.into());
        out.insert("shareId".into(), self.share_id.into());
    }
}

fn tunnel_registration_identity(record: &Map<String, Value>) -> Option<(String, String)> {
    let token = record
        .get("registrationToken")
        .filter(|t| is_registration_token(t))?;
    let share_id = non_empty_string(record.get("shareId"))?;
    Some((js_str(token)?.to_owned(), share_id))
}

fn tunnel_request_identity(record: &Map<String, Value>) -> Option<RequestIdentity> {
    let (registration_token, share_id) = tunnel_registration_identity(record)?;
    let token = non_empty_string(record.get("token"))?;
    let id = safe_integer(record.get("id")).filter(|id| *id > 0)?;
    Some(RequestIdentity {
        registration_token,
        token,
        id,
        share_id,
    })
}

fn is_tunnel_share_spec(value: &Value) -> bool {
    let Some(v) = value.as_object() else {
        return false;
    };
    let string = |key: &str| v.get(key).is_some_and(is_js_string);
    let optional_string = |key: &str| v.get(key).is_none_or(is_js_string);
    non_empty_string(v.get("shareId")).is_some()
        && string("sessionId")
        && string("sessionTitle")
        && matches!(
            v.get("accessMode").and_then(js_str),
            Some("open" | "selected")
        )
        && string("relay")
        && string("gatewayToken")
        && string("ownerDisplayName")
        && optional_string("ownerProviderId")
        && optional_string("ownerTenantId")
        && optional_string("dshVersion")
        && v.get("platform").is_none_or(|platform| {
            LIVESHARE_OWNER_PLATFORMS
                .iter()
                .any(|known| js_str(platform) == Some(known))
        })
        && optional_string("ownerInstanceId")
        && v.get("allowsFork").is_none_or(Value::is_boolean)
        && v.get("sessionMode")
            .is_none_or(|mode| matches!(js_str(mode), Some("view" | "write")))
        && v.get("connection").is_none_or(|connection| {
            connection
                .as_object()
                .is_some_and(|c| matches!(c.get("mode").and_then(js_str), Some("relay" | "direct")))
        })
        && optional_string("ownerCredential")
        && v.get("allowedSubjectIds").is_some_and(is_subject_ids)
        && v.get("expiresAt")
            .is_none_or(|e| js_str(e).is_some_and(is_finite_date))
}

fn is_share_rpc_actor(value: &Value) -> bool {
    // `typeof value === 'object'` admits arrays; an array carries none of the required keys.
    let Some(actor) = value.as_object() else {
        return false;
    };
    non_empty_string(actor.get("providerId")).is_some()
        && non_empty_string(actor.get("tenantId")).is_some()
        && non_empty_string(actor.get("subjectId")).is_some()
        && actor
            .get("displayName")
            .is_none_or(|name| js_str(name).is_some_and(|n| !n.is_empty()))
        && actor.get("credential").is_none_or(is_js_string)
}

/// `/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i`.
pub fn is_registration_token(value: &Value) -> bool {
    let Some(text) = js_str(value) else {
        return false;
    };
    let b = text.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            14 => *c == b'4',
            19 => matches!(c.to_ascii_lowercase(), b'8' | b'9' | b'a' | b'b'),
            _ => c.is_ascii_hexdigit(),
        })
}

fn is_subject_ids(value: &Value) -> bool {
    value.as_array().is_some_and(|ids| {
        ids.iter()
            .all(|id| js_str(id).is_some_and(|s| !s.is_empty()))
    })
}

fn non_empty_string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(js_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// `Number.isSafeInteger(value) ? value : undefined`, as an integer.
pub(crate) fn safe_integer(value: Option<&Value>) -> Option<i64> {
    let number = value?.as_number()?;
    if let Some(i) = number.as_i64() {
        return (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER)
            .contains(&i)
            .then_some(i);
    }
    let f = number.as_f64()?;
    (f.is_finite() && f.trunc() == f && f.abs() <= MAX_SAFE_INTEGER as f64).then_some(f as i64)
}

const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

fn http_status(value: Option<&Value>) -> Option<i64> {
    safe_integer(value).filter(|status| (100..=599).contains(status))
}

/// One frame's envelope: the record and the positive safe-integer `id` every accepted frame carries.
fn frame_envelope(value: &Value) -> Option<(&Map<String, Value>, i64)> {
    let record = value.as_object()?;
    let id = safe_integer(record.get("id")).filter(|id| *id > 0)?;
    Some((record, id))
}

fn decode_frame_envelope(text: &str) -> Option<(JsJson, i64)> {
    let value = super::js_json::parse(text)?;
    let (_, id) = frame_envelope(&value)?;
    Some((value, id))
}

/// `String(number)` for a JSON number.
fn js_number_string(number: &serde_json::Number) -> String {
    // JavaScript holds every number as a double, so integers above 2^53 round first.
    super::number_text(number.as_f64().unwrap_or(f64::NAN))
}
