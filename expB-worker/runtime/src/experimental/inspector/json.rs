//! `shared/json.ts`, `shared/identity.ts` and `shared/validation.ts`: lossless JSON values, the
//! 1..256 code-unit identifier rule and exact-field readers used by every wire format.

use serde_json::{Map, Value};
use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// `isJsonValue`: finite numbers without negative zero, recursively. serde values cannot hold
/// the JavaScript-only rejections (cycles, accessors, exotic arrays, symbols).
pub fn is_json_value(value: &Value) -> bool {
    match value {
        Value::Number(n) => match n.as_f64() {
            Some(f) => f.is_finite() && !(f == 0.0 && f.is_sign_negative()),
            None => false,
        },
        Value::Array(items) => items.iter().all(is_json_value),
        Value::Object(map) => map.values().all(is_json_value),
        _ => true,
    }
}

/// `requireJsonObject`.
pub fn require_json_object<'a>(value: &'a Value, label: &str) -> Result<&'a Map<String, Value>, String> {
    match value {
        Value::Object(map) if is_json_value(value) => Ok(map),
        _ => Err(format!("inspector protocol: {label} must be a JSON object")),
    }
}

/// `jsonByteLength`: UTF-8 bytes of `JSON.stringify(value)`.
pub fn json_byte_length(value: &Value) -> usize {
    serde_json::to_string(value).map(|text| text.len()).unwrap_or(0)
}

/// `inspectorId`: 1 to 256 UTF-16 code units.
pub fn inspector_id(value: &str, label: &str) -> Result<String, String> {
    let units = value.encode_utf16().count();
    if units == 0 || units > 256 {
        return Err(format!("inspector protocol: {label} must contain 1 to 256 characters"));
    }
    Ok(value.to_string())
}

/// `wireId`.
pub fn wire_id(value: &Value, label: &str) -> Result<String, String> {
    match value {
        Value::String(text) => inspector_id(text, label),
        _ => Err(format!("inspector protocol: {label} must be a string")),
    }
}

/// `exactObject`.
pub fn exact_object<'a>(value: &'a Value, keys: &[&str], label: &str) -> Result<&'a Map<String, Value>, String> {
    match value {
        Value::Object(map) => {
            exact_keys(map, keys, label)?;
            Ok(map)
        }
        _ => Err(format!("inspector protocol: {label} must be an object")),
    }
}

/// `exactKeys`.
pub fn exact_keys(value: &Map<String, Value>, keys: &[&str], label: &str) -> Result<(), String> {
    for key in value.keys() {
        if !keys.contains(&key.as_str()) {
            return Err(format!(
                "inspector protocol: {label} has unknown field {}",
                Value::String(key.clone())
            ));
        }
    }
    Ok(())
}

/// `optionalString`.
pub fn optional_string(value: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match value.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("inspector protocol: {key} must be a string")),
    }
}

/// `optionalBoolean`.
pub fn optional_boolean(value: &Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    match value.get(key) {
        None => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(format!("inspector protocol: {key} must be a boolean")),
    }
}

/// `optionalNonNegativeNumber`.
pub fn optional_non_negative_number(value: &Map<String, Value>, key: &str) -> Result<Option<f64>, String> {
    match value.get(key) {
        None => Ok(None),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(f) if f.is_finite() && f >= 0.0 => Ok(Some(f)),
            _ => Err(format!("inspector protocol: {key} must be a non-negative finite number")),
        },
        Some(_) => Err(format!("inspector protocol: {key} must be a non-negative finite number")),
    }
}

fn origin() -> Instant {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    *ORIGIN.get_or_init(Instant::now)
}

/// `performance.now()` against a process-wide origin; the host source's `timeOriginMs` is 0, so a
/// CDP `timestamp` is this value in seconds.
pub fn monotonic_ms() -> f64 {
    origin().elapsed().as_secs_f64() * 1_000.0
}

/// `Date.now()`.
pub fn wall_time_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}
