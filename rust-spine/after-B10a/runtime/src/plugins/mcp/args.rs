//! The slice of packages/core/tools the MCP tools rely on: argument
//! parsing (`parseArguments`), `validateJsonSchemaValue`, `ToolArgsError` and
//! the `toolErrorResult` rendering. A verbatim copy of `plugins/fs/schema.rs`
//! (core-fs), which is not mounted in this build yet; the integrator dedupes
//! the two once both land.
use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolOutcome};
use serde_json::{Map, Value};

/// A thrown failure with its `HarnessError` identity (`{ name, code }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
    pub name: Option<&'static str>,
    pub code: Option<String>,
}

impl ToolFailure {
    pub fn args(violations: Vec<String>) -> Self {
        Self {
            message: format!("invalid arguments: {}", violations.join("; ")),
            name: Some("ToolArgsError"),
            code: Some("INVALID_ARGS".into()),
        }
    }
    pub fn arg(violation: impl Into<String>) -> Self {
        Self::args(vec![violation.into()])
    }
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            name: None,
            code: None,
        }
    }
    pub fn named(message: impl Into<String>, name: &'static str, code: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            name: Some(name),
            code: Some(code.into()),
        }
    }
    /// `toolErrorResult(error)`: `Error: <message>` and, for a
    /// `HarnessError`, its `{ name, code }` identity.
    pub fn outcome(&self) -> ToolOutcome {
        let info = match (self.name, &self.code) {
            (Some(name), Some(code)) => Some(ToolErrorInfo { name: name.to_owned(), code: code.clone(), reason: None }),
            _ => None,
        };
        ToolOutcome::failure(self.message.clone(), info)
    }
}

/// `parseArguments(raw)`: empty → `{}`, invalid JSON kept as the raw string.
pub fn parse_arguments(arguments: &Value) -> Value {
    match arguments {
        Value::String(raw) if raw.is_empty() => Value::Object(Map::new()),
        Value::String(raw) => serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.clone())),
        Value::Null => Value::Object(Map::new()),
        other => other.clone(),
    }
}

fn diagnostic_path(path: &str) -> &str {
    if path.is_empty() {
        "arguments"
    } else {
        path
    }
}

fn property_path(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

fn is_json_number(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.as_f64().is_some_and(|f| f.is_finite() && !(f == 0.0 && f.is_sign_negative())),
        _ => false,
    }
}

fn is_integer(value: &Value) -> bool {
    is_json_number(value) && value.as_f64().is_some_and(|f| f.fract() == 0.0)
}

/// JavaScript `===` between JSON scalars.
fn scalar_eq(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (a, b) => a == b,
    }
}

fn check_scalar(node: &Map<String, Value>, value: &Value, path: &str) -> Vec<String> {
    if let Some(Value::Array(allowed)) = node.get("enum") {
        if !allowed.iter().any(|entry| scalar_eq(entry, value)) {
            return vec![format!(
                "\"{}\" must be one of {}",
                diagnostic_path(path),
                serde_json::to_string(allowed).unwrap_or_default()
            )];
        }
    }
    if let Some(constant) = node.get("const") {
        if !scalar_eq(constant, value) {
            return vec![format!(
                "\"{}\" must be {}",
                diagnostic_path(path),
                serde_json::to_string(constant).unwrap_or_default()
            )];
        }
    }
    Vec::new()
}

/// `validateJsonSchemaValue(schema, value, path)`.
pub fn validate(schema: &Value, value: &Value, path: &str) -> Vec<String> {
    let Value::Object(node) = schema else {
        return Vec::new();
    };
    if let Some(Value::Array(branches)) = node.get("oneOf") {
        let matches = branches
            .iter()
            .filter(|branch| validate(branch, value, path).is_empty())
            .count();
        return if matches == 1 {
            Vec::new()
        } else {
            vec![format!(
                "\"{}\" must match exactly one oneOf branch (matched {matches})",
                diagnostic_path(path)
            )]
        };
    }
    let p = diagnostic_path(path);
    match node.get("type").and_then(Value::as_str) {
        None => Vec::new(),
        Some("object") => {
            let Value::Object(object) = value else {
                return vec![format!("\"{p}\" must be an object")];
            };
            let empty = Map::new();
            let properties = node.get("properties").and_then(Value::as_object).unwrap_or(&empty);
            let mut violations = Vec::new();
            if let Some(Value::Array(required)) = node.get("required") {
                for key in required.iter().filter_map(Value::as_str) {
                    if !object.contains_key(key) {
                        violations.push(format!("missing required property \"{}\"", property_path(path, key)));
                    }
                }
            }
            for (key, child) in properties {
                if let Some(entry) = object.get(key) {
                    violations.extend(validate(child, entry, &property_path(path, key)));
                }
            }
            if node.get("additionalProperties") == Some(&Value::Bool(false)) {
                for key in object.keys() {
                    if !properties.contains_key(key) {
                        violations.push(format!(
                            "\"{}\" is not a declared property (additionalProperties: false)",
                            property_path(path, key)
                        ));
                    }
                }
            }
            violations
        }
        Some("array") => {
            let Value::Array(items) = value else {
                return vec![format!("\"{p}\" must be an array")];
            };
            let mut violations = Vec::new();
            if let Some(item) = node.get("items") {
                for (index, entry) in items.iter().enumerate() {
                    violations.extend(validate(item, entry, &format!("{path}[{index}]")));
                }
            }
            violations
        }
        Some("string") => match value {
            Value::String(_) => check_scalar(node, value, path),
            _ => vec![format!("\"{p}\" must be a string")],
        },
        Some("number") => match value {
            Value::Number(_) if is_json_number(value) => check_scalar(node, value, path),
            Value::Number(_) => vec![format!("\"{p}\" must be a finite JSON number")],
            _ => vec![format!("\"{p}\" must be a number")],
        },
        Some("integer") => {
            if is_integer(value) {
                check_scalar(node, value, path)
            } else {
                vec![format!("\"{p}\" must be an integer")]
            }
        }
        Some("boolean") => match value {
            Value::Bool(_) => check_scalar(node, value, path),
            _ => vec![format!("\"{p}\" must be a boolean")],
        },
        Some("null") => match value {
            Value::Null => check_scalar(node, value, path),
            _ => vec![format!("\"{p}\" must be null")],
        },
        Some(_) => Vec::new(),
    }
}

/// Parse and validate one call's arguments against `parameters`.
pub fn checked_arguments(parameters: &Value, arguments: &Value) -> Result<Value, ToolFailure> {
    let args = parse_arguments(arguments);
    let violations = validate(parameters, &args, "");
    if violations.is_empty() {
        Ok(args)
    } else {
        Err(ToolFailure::args(violations))
    }
}

