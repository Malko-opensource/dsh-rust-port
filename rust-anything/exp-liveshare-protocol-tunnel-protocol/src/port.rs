//! Adapter for the product's `experimental::liveshare_protocol::tunnel_protocol`, used only by this
//! comparison. The product files are included by path, so the diff checks shipped code.
#![forbid(unsafe_code)]
#![allow(dead_code)]
use serde_json::Value;

#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/liveshare_protocol/js_date.rs"]
mod js_date;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/liveshare_protocol/tunnel_protocol.rs"]
mod tunnel_protocol;

// Sliced from the product's `scalar_ops.rs` by the verify script.
fn number_text(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN"
        } else if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .into();
    }
    if value == 0.0 {
        return "0".into();
    }
    let decimal = serde_json::Number::from_f64(value.abs())
        .expect("finite")
        .to_string();
    let (mantissa, exponent) = decimal
        .split_once('e')
        .map_or((decimal.as_str(), 0), |(s, p)| {
            (s, p.parse::<i32>().expect("decimal exponent"))
        });
    let mut point = mantissa.find('.').unwrap_or(mantissa.len()) as i32 + exponent;
    let all = mantissa.replace('.', "");
    let significant = all.trim_start_matches('0');
    point -= (all.len() - significant.len()) as i32;
    let digits = significant.trim_end_matches('0');
    let mut out = if value.is_sign_negative() {
        String::from("-")
    } else {
        String::new()
    };
    if point <= -6 || point > 21 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{:+}", point - 1));
    } else if point <= 0 {
        out.push_str("0.");
        out.push_str(&"0".repeat((-point) as usize));
        out.push_str(digits);
    } else if (point as usize) >= digits.len() {
        out.push_str(digits);
        out.push_str(&"0".repeat(point as usize - digits.len()));
    } else {
        out.push_str(&digits[..point as usize]);
        out.push('.');
        out.push_str(&digits[point as usize..]);
    }
    out
}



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
