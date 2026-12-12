//! Adapter for the product's `experimental::liveshare_protocol::tunnel_protocol`, used only by this
//! comparison. The product files are included by path, so the diff checks shipped code.
#![forbid(unsafe_code)]
#![allow(dead_code)]
use serde_json::Value;

#[path = "@RUNTIME@/experimental/liveshare_protocol/js_date.rs"]
mod js_date;
#[path = "@RUNTIME@/experimental/liveshare_protocol/tunnel_protocol.rs"]
mod tunnel_protocol;

// Sliced from the product's `scalar_ops.rs` by the verify script.
@NUMBER_TEXT@

/// Recorded arguments mark `undefined` as `{"$undefined": true}`; an own property holding
/// `undefined` reads as absent in every check the original makes.
fn plain(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, v)| !crate::js::is_undefined(v))
                .map(|(k, v)| (k, plain(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(plain).collect()),
        other => other,
    }
}

fn undef(value: Option<Value>) -> Value {
    value.unwrap_or_else(crate::js::undefined)
}

pub fn viewer_request_fields(body: serde_json::Value) -> Result<serde_json::Value, String> {
    let (op, stream_id) = tunnel_protocol::viewer_request_fields(&plain(body));
    Ok(serde_json::json!({ "op": op, "streamId": stream_id }))
}

pub fn parse_gateway_frame(text: String) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::parse_gateway_frame(&text).map(Into::into)))
}

pub fn parse_relay_frame(text: String) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::parse_relay_frame(&text).map(Into::into)))
}

pub fn unsupported_frame_refusal(text: String) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::unsupported_frame_refusal(&text).map(Into::into)))
}

pub fn rejected_command_share_id(value: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::rejected_command_share_id(&plain(value)).map(Into::into)))
}

pub fn parse_share_access_state(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::parse_share_access_state(&plain(value)).map(Into::into)))
}

pub fn parse_tunnel_worker_command(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::parse_tunnel_worker_command(&plain(value)).map(Into::into)))
}

pub fn parse_tunnel_worker_event(
    value: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(undef(tunnel_protocol::parse_tunnel_worker_event(&plain(value)).map(Into::into)))
}
