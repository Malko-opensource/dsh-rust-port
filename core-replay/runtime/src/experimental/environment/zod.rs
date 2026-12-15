//! The zod 4 issue lists the environment schemas throw, as `JSON.stringify(issues, null, 2)`.

use serde_json::{json, Map, Value};

/// One zod issue, already in zod's key order.
pub type Issue = Value;

pub fn too_small(path: &[&str], minimum: f64, inclusive: bool, origin: &str) -> Issue {
    let unit = if origin == "string" {
        format!(
            "Too small: expected string to have {}{} characters",
            if inclusive { ">=" } else { ">" },
            num(minimum)
        )
    } else {
        format!(
            "Too small: expected number to be {}{}",
            if inclusive { ">=" } else { ">" },
            num(minimum)
        )
    };
    json!({ "origin": origin, "code": "too_small", "minimum": number(minimum), "inclusive": inclusive, "path": path, "message": unit })
}

pub fn too_big(path: &[&str], maximum: f64) -> Issue {
    json!({ "origin": "number", "code": "too_big", "maximum": number(maximum), "inclusive": true, "path": path,
        "message": format!("Too big: expected number to be <={}", num(maximum)) })
}

pub fn invalid_type(path: &[&str], expected: &str, received: &str) -> Issue {
    let mut issue = Map::new();
    issue.insert("expected".into(), expected.into());
    if expected == "int" {
        issue.insert("format".into(), "safeint".into());
    }
    issue.insert("code".into(), "invalid_type".into());
    issue.insert("path".into(), json!(path));
    issue.insert(
        "message".into(),
        format!("Invalid input: expected {expected}, received {received}").into(),
    );
    Value::Object(issue)
}

pub fn custom(path: &[&str], message: &str) -> Issue {
    json!({ "code": "custom", "path": path, "message": message })
}

pub fn unrecognized_keys(keys: &[String]) -> Issue {
    let message = if keys.len() == 1 {
        format!("Unrecognized key: \"{}\"", keys[0])
    } else {
        format!(
            "Unrecognized keys: {}",
            keys.iter()
                .map(|k| format!("\"{k}\""))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    json!({ "code": "unrecognized_keys", "keys": keys, "path": [], "message": message })
}

/// The message of the `ZodError` the issues make.
pub fn message(issues: &[Issue]) -> String {
    serde_json::to_string_pretty(issues).expect("issues serialize")
}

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

fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn num(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `z.number().int().positive().max(2_147_483_647)` plus an optional `.min(min)`: the issues of one field.
pub fn positive_int(path: &str, value: Option<&Value>, min: Option<f64>) -> Vec<Issue> {
    let p = [path];
    let Some(n) = value.and_then(Value::as_f64) else {
        return vec![invalid_type(&p, "number", received(value))];
    };
    if n.fract() != 0.0 || n.abs() > 9_007_199_254_740_991.0 {
        return vec![invalid_type(&p, "int", "number")];
    }
    let mut issues = Vec::new();
    if n <= 0.0 {
        issues.push(too_small(&p, 0.0, false, "number"));
    }
    if n > 2_147_483_647.0 {
        issues.push(too_big(&p, 2_147_483_647.0));
    }
    if let Some(min) = min {
        if n < min {
            issues.push(too_small(&p, min, true, "number"));
        }
    }
    issues
}
