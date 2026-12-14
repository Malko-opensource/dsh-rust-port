//! The zod 4 object checks the subagent control schemas run, with zod's
//! issue shapes, key order and messages (recorded from the original:
//! core-subagent/expected/control.json).
use serde_json::{json, Map, Value};

/// What zod names a received value in `invalid_type`.
pub fn received(value: Option<&Value>) -> &'static str {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

fn invalid_type(path: Vec<Value>, expected: &str, value: Option<&Value>) -> Value {
    json!({
        "expected": expected,
        "code": "invalid_type",
        "path": path,
        "message": format!("Invalid input: expected {expected}, received {}", received(value)),
    })
}

/// One field rule of a non-strict `z.object`.
pub enum Field {
    /// `z.string().min(1)`, optionally `.optional()`.
    NonEmptyString { optional: bool },
    /// `z.enum([...])`.
    Enum(&'static [&'static str]),
}

/// `z.object(shape).safeParse(value)`'s issues; empty when it passes.
pub fn object_issues(value: &Value, shape: &[(&str, Field)]) -> Vec<Value> {
    let Value::Object(map) = value else {
        return vec![invalid_type(Vec::new(), "object", Some(value))];
    };
    let mut issues = Vec::new();
    for (key, field) in shape {
        let path = vec![Value::String((*key).to_owned())];
        let item = map.get(*key);
        match field {
            Field::NonEmptyString { optional } => match item {
                None if *optional => {}
                Some(Value::String(text)) => {
                    if text.encode_utf16().count() < 1 {
                        issues.push(too_small("string", path));
                    }
                }
                other => {
                    issues.push(invalid_type(path.clone(), "string", other));
                    // zod 4 still runs the length check on a lengthable value.
                    if let Some(origin) = other.and_then(lengthable_origin) {
                        // `length >= minimum` fails, so NaN is too small too.
                        if !(length_of(other.unwrap()) >= 1.0) {
                            issues.push(too_small(origin, path));
                        }
                    }
                }
            },
            Field::Enum(values) => {
                if !item.and_then(Value::as_str).is_some_and(|text| values.contains(&text)) {
                    let names: Vec<String> = values.iter().map(|v| format!("\"{v}\"")).collect();
                    issues.push(json!({
                        "code": "invalid_value",
                        "values": values,
                        "path": path,
                        "message": format!("Invalid option: expected one of {}", names.join("|")),
                    }));
                }
            }
        }
    }
    issues
}

/// `too_small` for `.min(1)` on a value of this origin.
fn too_small(origin: &str, path: Vec<Value>) -> Value {
    let message = match origin {
        "string" => "Too small: expected string to have >=1 characters".to_owned(),
        "array" => "Too small: expected array to have >=1 items".to_owned(),
        other => format!("Too small: expected {other} to be >=1"),
    };
    let mut issue = Map::new();
    issue.insert("origin".into(), origin.into());
    issue.insert("code".into(), "too_small".into());
    issue.insert("minimum".into(), 1.into());
    issue.insert("inclusive".into(), true.into());
    issue.insert("path".into(), path.into());
    issue.insert("message".into(), message.into());
    Value::Object(issue)
}

/// The origin zod names for a value with a `length` (`getLengthableOrigin`).
fn lengthable_origin(value: &Value) -> Option<&'static str> {
    match value {
        Value::Array(_) => Some("array"),
        Value::Object(map) if map.contains_key("length") => Some("unknown"),
        _ => None,
    }
}

/// `value.length` as JavaScript's `<` compares it with a number.
fn length_of(value: &Value) -> f64 {
    match value {
        Value::Array(items) => items.len() as f64,
        Value::Object(map) => js_to_number(&map["length"]),
        _ => f64::NAN,
    }
}

/// JavaScript `ToNumber` for a JSON value (decimal strings only).
fn js_to_number(value: &Value) -> f64 {
    match value {
        Value::Null => 0.0,
        Value::Bool(flag) => f64::from(u8::from(*flag)),
        Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
        Value::String(text) => {
            let text = text.trim();
            if text.is_empty() {
                0.0
            } else {
                text.parse().unwrap_or(f64::NAN)
            }
        }
        Value::Array(items) => match items.as_slice() {
            [] => 0.0,
            [only] if !only.is_array() && !only.is_object() => match only {
                Value::Null => 0.0,
                Value::String(_) => js_to_number(only),
                other => js_to_number(&Value::String(other.to_string())),
            },
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}
