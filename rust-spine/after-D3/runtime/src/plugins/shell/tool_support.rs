//! The parts of `defineTool` (packages/core/tools) the shell and job tools
//! depend on: argument parsing, implicit-schema validation with the
//! original's violation texts, the JSON schema advertised to the model, and
//! the normalized error result (`toolErrorResult`).
use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolOutcome};
use serde_json::{json, Map, Value};

pub const TOOL_ABORTED: &str = "ABORTED";
pub const TOOL_CONTEXT_UNAVAILABLE: &str = "TOOL_CONTEXT_UNAVAILABLE";

/// A declared parameter type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamType {
    String,
    Number,
    Boolean,
}

/// One implicit-schema property.
#[derive(Clone, Debug)]
pub struct Param {
    pub name: &'static str,
    pub kind: ParamType,
    pub required: bool,
    pub description: String,
    pub enumeration: Option<Vec<Value>>,
}

impl Param {
    pub fn new(name: &'static str, kind: ParamType, description: impl Into<String>) -> Self {
        Self {
            name,
            kind,
            required: false,
            description: description.into(),
            enumeration: None,
        }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn one_of(mut self, values: Vec<Value>) -> Self {
        self.enumeration = Some(values);
        self
    }
}

/// The model-facing JSON schema of an implicit open object root.
pub fn parameters_schema(params: &[Param]) -> Value {
    let mut properties = Map::new();
    for param in params {
        let mut node = Map::new();
        node.insert(
            "type".into(),
            match param.kind {
                ParamType::String => "string",
                ParamType::Number => "number",
                ParamType::Boolean => "boolean",
            }
            .into(),
        );
        node.insert("description".into(), param.description.clone().into());
        if let Some(values) = &param.enumeration {
            node.insert("enum".into(), Value::Array(values.clone()));
        }
        properties.insert(param.name.into(), Value::Object(node));
    }
    let mut schema = Map::new();
    schema.insert("type".into(), "object".into());
    schema.insert("properties".into(), Value::Object(properties));
    let required: Vec<Value> = params
        .iter()
        .filter(|param| param.required)
        .map(|param| param.name.into())
        .collect();
    if !required.is_empty() {
        schema.insert("required".into(), Value::Array(required));
    }
    Value::Object(schema)
}

/// Model arguments: JSON text parsed, empty text `{}`, malformed text kept as text (`parseArguments`).
pub fn parse_arguments(arguments: &Value) -> Value {
    match arguments {
        Value::String(raw) if raw.is_empty() => json!({}),
        Value::String(raw) => serde_json::from_str(raw).unwrap_or_else(|_| arguments.clone()),
        Value::Null => json!({}),
        other => other.clone(),
    }
}

/// Validate arguments against the implicit schema (`validateArgs`), violations in walk order.
pub fn validate_args(params: &[Param], args: &Value) -> Vec<String> {
    let Value::Object(object) = args else {
        return vec!["\"arguments\" must be an object".into()];
    };
    let mut violations = Vec::new();
    for param in params.iter().filter(|param| param.required) {
        if !object.contains_key(param.name) {
            violations.push(format!("missing required property \"{}\"", param.name));
        }
    }
    for param in params {
        let Some(value) = object.get(param.name) else {
            continue;
        };
        let typed = match param.kind {
            ParamType::String => value.is_string().then_some(()).ok_or("must be a string"),
            ParamType::Number => value.is_number().then_some(()).ok_or("must be a number"),
            ParamType::Boolean => value.is_boolean().then_some(()).ok_or("must be a boolean"),
        };
        match typed {
            Err(text) => violations.push(format!("\"{}\" {text}", param.name)),
            Ok(()) => {
                if let Some(allowed) = &param.enumeration {
                    if !allowed.contains(value) {
                        violations.push(format!(
                            "\"{}\" must be one of {}",
                            param.name,
                            Value::Array(allowed.clone())
                        ));
                    }
                }
            }
        }
    }
    violations
}

/// A thrown tool failure: its message and optional harness identity.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolError {
    pub message: String,
    /// `{ name, code }` for harness errors (`ToolErrorInfo`).
    pub info: Option<(String, String)>,
    /// The thrown value is a cancellation without identity of its own: the
    /// caller signal's reason or an `Error` named `AbortError`
    /// (`isUnclassifiedCancellation`). See [`ToolError::after_body`].
    pub cancellation: bool,
}

impl ToolError {
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            info: None,
            cancellation: false,
        }
    }

    pub fn harness(name: &str, code: &str, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            info: Some((name.into(), code.into())),
            cancellation: false,
        }
    }

    /// A thrown cancellation with no identity of its own (an `AbortError`
    /// or the caller's abort reason), keeping its message.
    pub fn cancellation(message: impl Into<String>) -> Self {
        Self {
            cancellation: true,
            ..Self::plain(message)
        }
    }

    /// The pipeline's classification of a body failure (`dispatchToolBody`):
    /// once the caller aborted, an unclassified cancellation keeps its
    /// message and gains `{ AbortError, ABORTED }`; a harness error and any
    /// other failure stay unchanged.
    pub fn after_body(self, caller_aborted: bool) -> Self {
        if caller_aborted && self.cancellation && self.info.is_none() {
            Self::harness("AbortError", TOOL_ABORTED, self.message)
        } else {
            self
        }
    }

    /// `new ToolArgsError(violations)`.
    pub fn args(violations: &[String]) -> Self {
        Self::harness(
            "ToolArgsError",
            "INVALID_ARGS",
            format!("invalid arguments: {}", violations.join("; ")),
        )
    }

    /// The tool body's AbortError (`toolAborted()`).
    pub fn aborted() -> Self {
        Self::harness("AbortError", TOOL_ABORTED, "tool call aborted")
    }

    /// The normalized result (`toolErrorResult`): content `Error: <message>`
    /// and the failure with its harness identity (persisted as `error`).
    pub fn outcome(&self) -> ToolOutcome {
        ToolOutcome::failure(
            self.message.clone(),
            self.info.as_ref().map(|(name, code)| ToolErrorInfo {
                name: name.clone(),
                code: code.clone(),
                reason: None,
            }),
        )
    }

    /// The `error` field the original records on `tool/result`.
    pub fn error_value(&self) -> Value {
        let mut error = json!({"message": self.message});
        if let Some((name, code)) = &self.info {
            error["info"] = json!({"name": name, "code": code});
        }
        error
    }
}

/// A JS number as JSON: integral values without a fraction, as `JSON.stringify` writes them.
pub fn js_value(number: f64) -> Value {
    super::signal::json_number(number).parse::<Value>().unwrap_or(Value::Null)
}

/// A success: its rendered text, its canonical value (what the original's
/// `execute` returns), and presentation metadata.
pub fn text_outcome(text: String, meta: Option<Value>, value: Value) -> ToolOutcome {
    ToolOutcome {
        meta,
        ..ToolOutcome::success(vec![json!({"type": "text", "text": text})], value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Vec<Param> {
        vec![
            Param::new("description", ParamType::String, "d").required(),
            Param::new("command", ParamType::String, "c").required(),
            Param::new("timeoutMs", ParamType::Number, "t"),
            Param::new("mode", ParamType::String, "m").one_of(vec!["a".into(), "b".into()]),
        ]
    }

    #[test]
    fn validates_like_the_implicit_schema_walk() {
        assert_eq!(
            validate_args(&params(), &json!({"command": 1, "timeoutMs": "x", "mode": "c"})),
            vec![
                "missing required property \"description\"",
                "\"command\" must be a string",
                "\"timeoutMs\" must be a number",
                "\"mode\" must be one of [\"a\",\"b\"]",
            ]
        );
        assert_eq!(
            validate_args(&params(), &parse_arguments(&json!("{not json"))),
            vec!["\"arguments\" must be an object"]
        );
        assert!(validate_args(&params(), &json!({"description": "d", "command": "c", "extra": 1})).is_empty());
        assert_eq!(
            ToolError::args(&["a".into(), "b".into()]).message,
            "invalid arguments: a; b"
        );
    }

    #[test]
    fn advertises_the_captured_schema_shape() {
        let schema = parameters_schema(&params()[..2]);
        assert_eq!(
            schema,
            json!({"type": "object", "properties": {
                "description": {"type": "string", "description": "d"},
                "command": {"type": "string", "description": "c"}
            }, "required": ["description", "command"]})
        );
        assert_eq!(parameters_schema(&[]), json!({"type": "object", "properties": {}}));
    }
}
