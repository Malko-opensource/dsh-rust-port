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

fn origin() -> &'static (Instant, f64) {
    static ORIGIN: OnceLock<(Instant, f64)> = OnceLock::new();
    ORIGIN.get_or_init(|| {
        let wall = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1_000.0).unwrap_or(0.0);
        (Instant::now(), wall)
    })
}

/// `performance.now()` against a process-wide origin.
pub fn monotonic_ms() -> f64 {
    origin().0.elapsed().as_secs_f64() * 1_000.0
}

/// `performance.timeOrigin`: the wall-clock time of the origin `monotonic_ms` counts from, so
/// Host and client records share one time scale in a merged Network session.
pub fn time_origin_ms() -> f64 {
    origin().1
}

/// `Date.now()`.
pub fn wall_time_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

/// Nesting bound of [`parse_wire_json`]: far above a valid frame (a Cordis tree within its
/// 256-node depth nests about 520 levels inside its envelope) and low enough that dropping
/// or validating the result cannot exhaust a thread stack.
pub const MAX_WIRE_JSON_DEPTH: usize = 2_048;

enum Open {
    Array(Vec<Value>),
    Object(Map<String, Value>, Option<String>),
}

/// `JSON.parse` for source frames. Unlike `serde_json::from_str` it has no 128-level recursion
/// limit (it is iterative, bounded by [`MAX_WIRE_JSON_DEPTH`]) and accepts an escaped lone
/// UTF-16 surrogate, which a Rust string stores as U+FFFD. A repeated key keeps its first
/// position and its last value, as in JavaScript.
pub fn parse_wire_json(text: &str) -> Result<Value, String> {
    let bytes = text.as_bytes();
    let mut at = 0usize;
    let mut stack: Vec<Open> = Vec::new();
    let err = |what: &str| Err(format!("invalid JSON: {what}"));
    loop {
        skip_ws(bytes, &mut at);
        // A value is expected here (after `[`, `,` or `:` or at the start).
        let value = match bytes.get(at) {
            Some(b'{') | Some(b'[') => {
                if stack.len() >= MAX_WIRE_JSON_DEPTH {
                    return err("nesting too deep");
                }
                let object = bytes[at] == b'{';
                at += 1;
                skip_ws(bytes, &mut at);
                if object {
                    if bytes.get(at) == Some(&b'}') {
                        at += 1;
                        Value::Object(Map::new())
                    } else {
                        let key = parse_key(bytes, &mut at)?;
                        stack.push(Open::Object(Map::new(), Some(key)));
                        continue;
                    }
                } else if bytes.get(at) == Some(&b']') {
                    at += 1;
                    Value::Array(Vec::new())
                } else {
                    stack.push(Open::Array(Vec::new()));
                    continue;
                }
            }
            Some(b'"') => Value::String(parse_string(bytes, &mut at)?),
            Some(b't') if bytes[at..].starts_with(b"true") => { at += 4; Value::Bool(true) }
            Some(b'f') if bytes[at..].starts_with(b"false") => { at += 5; Value::Bool(false) }
            Some(b'n') if bytes[at..].starts_with(b"null") => { at += 4; Value::Null }
            Some(b'-') | Some(b'0'..=b'9') => {
                let start = at;
                at += 1;
                while matches!(bytes.get(at), Some(b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')) {
                    at += 1;
                }
                match text[start..at].parse::<serde_json::Number>() {
                    Ok(n) => Value::Number(n),
                    Err(_) => return err("number"),
                }
            }
            _ => return err("unexpected token"),
        };
        // Attach the value and close every container that ends here.
        let mut value = value;
        loop {
            let Some(top) = stack.last_mut() else {
                skip_ws(bytes, &mut at);
                return if at == bytes.len() { Ok(value) } else { err("trailing data") };
            };
            match top {
                Open::Array(items) => items.push(value),
                Open::Object(map, key) => {
                    map.insert(key.take().expect("pending key"), value);
                }
            }
            skip_ws(bytes, &mut at);
            let close = match (stack.last().expect("top"), bytes.get(at)) {
                (_, Some(b',')) => false,
                (Open::Array(_), Some(b']')) | (Open::Object(..), Some(b'}')) => true,
                _ => return err("expected separator"),
            };
            at += 1;
            if !close {
                if let Some(Open::Object(_, key)) = stack.last_mut() {
                    skip_ws(bytes, &mut at);
                    *key = Some(parse_key(bytes, &mut at)?);
                }
                break;
            }
            value = match stack.pop().expect("top") {
                Open::Array(items) => Value::Array(items),
                Open::Object(map, _) => Value::Object(map),
            };
        }
    }
}

fn skip_ws(bytes: &[u8], at: &mut usize) {
    while matches!(bytes.get(*at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        *at += 1;
    }
}

fn parse_key(bytes: &[u8], at: &mut usize) -> Result<String, String> {
    if bytes.get(*at) != Some(&b'"') {
        return Err("invalid JSON: expected key".into());
    }
    let key = parse_string(bytes, at)?;
    skip_ws(bytes, at);
    if bytes.get(*at) != Some(&b':') {
        return Err("invalid JSON: expected ':'".into());
    }
    *at += 1;
    Ok(key)
}

fn parse_string(bytes: &[u8], at: &mut usize) -> Result<String, String> {
    let bad = || Err("invalid JSON: string".to_string());
    *at += 1;
    let mut units: Vec<u16> = Vec::new();
    let mut out = String::new();
    let flush = |units: &mut Vec<u16>, out: &mut String| {
        out.extend(char::decode_utf16(units.drain(..)).map(|c| c.unwrap_or('\u{FFFD}')));
    };
    loop {
        let Some(&b) = bytes.get(*at) else { return bad() };
        match b {
            b'"' => {
                *at += 1;
                flush(&mut units, &mut out);
                return Ok(out);
            }
            b'\\' => {
                let Some(&e) = bytes.get(*at + 1) else { return bad() };
                *at += 2;
                let unit = match e {
                    b'"' => 0x22,
                    b'\\' => 0x5C,
                    b'/' => 0x2F,
                    b'b' => 0x08,
                    b'f' => 0x0C,
                    b'n' => 0x0A,
                    b'r' => 0x0D,
                    b't' => 0x09,
                    b'u' => {
                        let hex = bytes.get(*at..*at + 4).and_then(|h| std::str::from_utf8(h).ok());
                        let Some(unit) = hex.and_then(|h| u16::from_str_radix(h, 16).ok()) else { return bad() };
                        if !hex.is_some_and(|h| h.bytes().all(|c| c.is_ascii_hexdigit())) {
                            return bad();
                        }
                        *at += 4;
                        unit
                    }
                    _ => return bad(),
                };
                units.push(unit);
            }
            0x00..=0x1F => return bad(),
            _ => {
                flush(&mut units, &mut out);
                let start = *at;
                while matches!(bytes.get(*at), Some(&c) if c != b'"' && c != b'\\' && c >= 0x20) {
                    *at += 1;
                }
                // `text` is a `str`, and the run stops only at ASCII bytes, so this slice is UTF-8.
                out.push_str(std::str::from_utf8(&bytes[start..*at]).map_err(|_| "invalid JSON: string".to_string())?);
            }
        }
    }
}
