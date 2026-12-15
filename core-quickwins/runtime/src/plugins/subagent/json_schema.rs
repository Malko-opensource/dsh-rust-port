//! The JSON-schema subset of packages/core/tools json-schema.ts the subagent
//! packages use: `validateJsonSchemaValue` (structured output arguments) and
//! `assertObjectJsonSchema` (caller-supplied output schemas).
//!
//! `validate` duplicates plugins/fs/schema.rs, which is not mounted in the
//! shared tree; the integrator unifies the two.
use serde_json::{Map, Value};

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

const CONSTRAINT_KEYWORDS: &[&str] =
    &["type", "oneOf", "properties", "required", "additionalProperties", "items", "enum", "const"];
const ANNOTATION_KEYWORDS: &[&str] = &["description", "title", "default", "examples"];
const SCHEMA_TYPES: &[&str] = &["object", "array", "string", "number", "integer", "boolean", "null"];
const ONE_OF_SIBLING_KEYWORDS: &[&str] = &["properties", "required", "additionalProperties", "items", "enum", "const"];

fn scalar_matches(kind: &str, value: Option<&Value>) -> bool {
    match (kind, value) {
        ("string", Some(Value::String(_))) => true,
        ("number", Some(value)) => is_json_number(value),
        ("integer", Some(value)) => is_integer(value),
        ("boolean", Some(Value::Bool(_))) => true,
        ("null", Some(Value::Null)) => true,
        _ => false,
    }
}

fn check_object_tail(node: &Map<String, Value>, path: &str, violations: &mut Vec<String>) {
    if let Some(required) = node.get("required") {
        match required.as_array() {
            Some(keys) if keys.iter().all(Value::is_string) => {
                let empty = Map::new();
                let declared = node.get("properties").and_then(Value::as_object).unwrap_or(&empty);
                for key in keys.iter().filter_map(Value::as_str) {
                    if !declared.contains_key(key) {
                        violations.push(format!("{path}.required names \"{key}\" which is not in properties"));
                    }
                }
            }
            _ => violations.push(format!("{path}.required must be an array of strings")),
        }
    }
    if node.get("additionalProperties").is_some_and(|value| !value.is_boolean()) {
        violations.push(format!("{path}.additionalProperties must be a boolean"));
    }
}

/// `checkSchemaNode`: every violation of one raw schema tree, in walk order.
fn check_schema_node(schema: &Value, path: &str, violations: &mut Vec<String>) {
    let Value::Object(node) = schema else {
        violations.push(format!("{path} must be a schema object"));
        return;
    };
    for key in node.keys() {
        if CONSTRAINT_KEYWORDS.contains(&key.as_str()) || ANNOTATION_KEYWORDS.contains(&key.as_str()) {
            continue;
        }
        violations.push(format!(
            "{path}.{key} is not a supported keyword (subset: type/oneOf/properties/required/additionalProperties/items/enum/const + annotations)"
        ));
    }
    if node.get("description").is_some_and(|value| !value.is_string()) {
        violations.push(format!("{path}.description must be a string"));
    }
    if node.get("title").is_some_and(|value| !value.is_string()) {
        violations.push(format!("{path}.title must be a string"));
    }
    let (has_type, has_one_of) = (node.contains_key("type"), node.contains_key("oneOf"));
    if has_type && has_one_of {
        violations.push(format!("{path} cannot declare both type and oneOf"));
        return;
    }
    if !has_type && !has_one_of {
        for key in ONE_OF_SIBLING_KEYWORDS {
            if node.contains_key(*key) {
                violations.push(format!("{path}.{key} requires type or oneOf"));
            }
        }
        return;
    }
    if has_one_of {
        match node["oneOf"].as_array() {
            Some(branches) if branches.len() >= 2 => {
                for (index, branch) in branches.iter().enumerate() {
                    check_schema_node(branch, &format!("{path}.oneOf[{index}]"), violations);
                }
            }
            _ => violations.push(format!("{path}.oneOf must be an array of at least two schemas")),
        }
        for key in ONE_OF_SIBLING_KEYWORDS {
            if node.contains_key(*key) {
                violations.push(format!("{path}.{key} is not supported beside oneOf"));
            }
        }
        return;
    }
    let kind = match node["type"].as_str() {
        Some(kind) if SCHEMA_TYPES.contains(&kind) => kind,
        _ => {
            violations.push(if node["type"].is_array() {
                format!("{path}.type must be a single type string (type arrays are not supported)")
            } else {
                format!("{path}.type must be one of {}", SCHEMA_TYPES.join("/"))
            });
            return;
        }
    };
    let allowed_for: &[(&str, &[&str])] = &[
        ("properties", &["object"]),
        ("required", &["object"]),
        ("additionalProperties", &["object"]),
        ("items", &["array"]),
        ("enum", &["string", "number", "integer", "boolean", "null"]),
        ("const", &["string", "number", "integer", "boolean", "null"]),
    ];
    for (key, kinds) in allowed_for {
        if node.contains_key(*key) && !kinds.contains(&kind) {
            violations.push(format!("{path}.{key} is not supported on type \"{kind}\""));
        }
    }
    match kind {
        "object" => {
            if let Some(properties) = node.get("properties") {
                match properties.as_object() {
                    Some(entries) => {
                        for (key, child) in entries {
                            check_schema_node(child, &format!("{path}.properties.{key}"), violations);
                        }
                    }
                    None => violations.push(format!("{path}.properties must be an object of schemas")),
                }
            }
            check_object_tail(node, path, violations);
        }
        "array" => {
            if let Some(items) = node.get("items") {
                check_schema_node(items, &format!("{path}.items"), violations);
            }
        }
        _ => {
            let allowed = node.get("enum");
            let enum_valid = allowed.and_then(Value::as_array).is_some_and(|entries| {
                !entries.is_empty() && entries.iter().all(|entry| scalar_matches(kind, Some(entry)))
            });
            if allowed.is_some() && !enum_valid {
                violations.push(format!("{path}.enum must be a non-empty array of {kind} values"));
            }
            if let Some(constant) = node.get("const") {
                if !scalar_matches(kind, Some(constant)) {
                    violations.push(format!("{path}.const must be a {kind} value"));
                } else if enum_valid
                    && !allowed.unwrap().as_array().unwrap().iter().any(|entry| scalar_eq(entry, constant))
                {
                    violations.push(format!("{path}.const must be one of {path}.enum when both are declared"));
                }
            }
        }
    }
}

/// `assertObjectJsonSchema(schema)`: the supported subset with an object
/// root; the error is `JsonSchemaError`'s message (code UNSUPPORTED_SCHEMA).
pub fn assert_object_json_schema(schema: &Value) -> Result<(), String> {
    let mut violations = Vec::new();
    check_schema_node(schema, "schema", &mut violations);
    if violations.is_empty() && schema.get("type").and_then(Value::as_str) != Some("object") {
        violations.push("schema.type must be \"object\" (structured output is object-rooted)".into());
    }
    if violations.is_empty() {
        Ok(())
    } else {
        Err(format!("unsupported JSON schema: {}", violations.join("; ")))
    }
}
