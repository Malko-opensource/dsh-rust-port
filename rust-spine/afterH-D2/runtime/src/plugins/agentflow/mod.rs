//! Agent-flow packages: goals, plan mode, todos, compaction, the token meter
//! and the repeat-tool reminder.
//!
//! Design note (original 841f76d → Rust):
//! - One module per original package; each `apply` registers only through
//!   the host API (`ctx.provide`, the registries, `ctx.on`), as the package's
//!   TypeScript `apply` / `Service.init` does.
//! - Host facts the spine does not expose yet are reached through the seams
//!   of [`interim_host`] only.
//! - Packages: `dsh-goal` ([`goal`]), `dsh-tool-goal` ([`tool_goal`]),
//!   `dsh-command-goal` ([`command_goal`]), `dsh-goal-round-driver`
//!   ([`goal_round_driver`]), `dsh-plan-mode` ([`plan_mode`]),
//!   `dsh-tool-todo` ([`todo`]), `dsh-compaction` seam ([`compaction`]),
//!   `dsh-compaction-basic` ([`compaction_basic`]), `dsh-command-compact`
//!   ([`command_compact`]), `dsh-compaction-tool-result-pruner`
//!   ([`tool_result_pruner`]), `dsh-compaction-image-offload`
//!   ([`image_offload`]), `dsh-token-meter` ([`token_meter`]) and
//!   `dsh-repeat-tool-reminder` ([`repeat_tool_reminder`]).
pub mod assembler;
pub mod command_compact;
pub mod command_goal;
pub mod compaction;
pub mod compaction_basic;
mod dispatcher;
pub mod goal;
pub mod goal_round_driver;
pub mod image_offload;
pub mod interim_host;
pub mod plan_mode;
pub mod repeat_tool_reminder;
pub mod todo;
pub mod token_meter;
pub mod tool_goal;
pub mod tool_result_pruner;
#[cfg(test)]
mod tests;

use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolOutcome};
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    goal::plugin(name)
        .or_else(|| tool_goal::plugin(name))
        .or_else(|| command_goal::plugin(name))
        .or_else(|| goal_round_driver::plugin(name))
        .or_else(|| plan_mode::plugin(name))
        .or_else(|| todo::plugin(name))
        .or_else(|| compaction_basic::plugin(name))
        .or_else(|| command_compact::plugin(name))
        .or_else(|| tool_result_pruner::plugin(name))
        .or_else(|| image_offload::plugin(name))
        .or_else(|| token_meter::plugin(name))
        .or_else(|| repeat_tool_reminder::plugin(name))
}

/// A thrown `HarnessError`: message, class name and stable code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessError {
    pub name: &'static str,
    pub message: String,
    pub code: String,
}

impl HarnessError {
    pub fn new(name: &'static str, message: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            name,
            message: message.into(),
            code: code.into(),
        }
    }
}

impl std::fmt::Display for HarnessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// `toolErrorResult(error)`: `Error: <message>`. The routable `{ name, code }`
/// identity rides `ToolExecutionResult.error.info` in the original; the Rust
/// tools registry has no error-info field yet (host gap).
pub fn tool_error(message: &str) -> ToolOutcome {
    ToolOutcome::error(format!("Error: {message}"))
}

/// `toolErrorResult(error)` for a thrown harness error: content
/// `Error: <message>` and its `{ name, code }` identity, persisted as
/// `tool/result` `error` (core/tools pipeline.ts:768-797). A plain error
/// (no code) carries no identity.
pub fn tool_failure(error: &HarnessError) -> ToolOutcome {
    let info = (!error.code.is_empty()).then(|| ToolErrorInfo {
        name: error.name.into(),
        code: error.code.clone(),
        reason: None,
    });
    ToolOutcome::failure(error.message.clone(), info)
}

/// `new ToolArgsError(violations)`.
pub fn args_failure(violations: &[String]) -> ToolOutcome {
    tool_failure(&HarnessError::new("ToolArgsError", args_error(violations), "INVALID_ARGS"))
}

/// A success: its rendered text and its canonical output value.
pub fn tool_success(text: String, value: Value) -> ToolOutcome {
    ToolOutcome::success(vec![json!({"type": "text", "text": text})], value)
}

/// A successful result rendered as one text block.
pub fn tool_text(text: String) -> ToolOutcome {
    // Built from the host constructor, so fields the host adds keep their
    // defaults.
    let mut outcome = ToolOutcome::error(text);
    outcome.is_error = false;
    outcome
}

/// `createUserMessage({ content, source })`.
pub fn user_message(content: Vec<Value>, source: Value) -> Value {
    let mut message = Map::new();
    message.insert("content".into(), Value::Array(content));
    message.insert("source".into(), source);
    message.insert("role".into(), "user".into());
    message.insert("id".into(), super::new_id().into());
    Value::Object(message)
}

/// One text content block.
pub fn text_block(text: impl Into<String>) -> Value {
    json!({"type": "text", "text": text.into()})
}

/// JavaScript `String.prototype.trim`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(crate::js_text::space_char)
}

/// JavaScript `string.length` (UTF-16 code units).
pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// JavaScript `string.slice(0, end)` in UTF-16 code units.
pub fn js_slice_to(text: &str, end: usize) -> String {
    String::from_utf16_lossy(&text.encode_utf16().take(end).collect::<Vec<_>>())
}

/// `JSON.stringify(text)` for a string.
pub fn json_string(text: &str) -> String {
    serde_json::to_string(text).expect("string serializes")
}

/// `boundContextSummary(summary)`.
pub fn bound_context_summary(summary: &str) -> String {
    const MAX: usize = 120;
    if js_len(summary) <= MAX {
        summary.to_owned()
    } else {
        format!("{}…", js_slice_to(summary, MAX - 1))
    }
}

/// `Number.isSafeInteger(value)`, returning the integer.
pub fn safe_integer(value: &Value) -> Option<i64> {
    let number = value.as_f64()?;
    if !number.is_finite() || number.fract() != 0.0 || number.abs() > 9_007_199_254_740_991.0 {
        return None;
    }
    Some(number as i64)
}

/// JavaScript `String(number)` for the numbers these packages print.
pub fn js_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// A tool handler from a closure.
pub struct FnTool<F>(pub F);

impl<F> crate::plugin_host::registries::tools::ToolHandler for FnTool<F>
where
    F: Fn(
            crate::plugin_host::registries::tools::ToolInvocation,
        ) -> crate::plugin_host::BoxFuture<'static, ToolOutcome>
        + Send
        + Sync,
{
    fn execute(
        &self,
        call: crate::plugin_host::registries::tools::ToolInvocation,
    ) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
        (self.0)(call)
    }
}

/// [`FnTool`] that declares the original's output schema of the tool
/// with the default name `.1` (`ToolDefinition.output.schema`).
pub struct OutputFnTool<F>(pub F, pub String);

impl<F> crate::plugin_host::registries::tools::ToolHandler for OutputFnTool<F>
where
    F: Fn(
            crate::plugin_host::registries::tools::ToolInvocation,
        ) -> crate::plugin_host::BoxFuture<'static, ToolOutcome>
        + Send
        + Sync,
{
    fn execute(
        &self,
        call: crate::plugin_host::registries::tools::ToolInvocation,
    ) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
        (self.0)(call)
    }
    fn output_schema(&self) -> Option<Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema(&self.1)
    }
}

/// `parseArguments(raw)` (packages/core/tools/src/batch.ts:99): the model's
/// raw argument string as JSON; empty is `{}`, malformed stays the string.
pub fn parse_arguments(arguments: &Value) -> Value {
    match arguments {
        Value::String(raw) if raw.is_empty() => Value::Object(Map::new()),
        Value::String(raw) => serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.clone())),
        other => other.clone(),
    }
}

/// `ToolArgsError` text for violations (`invalid arguments: a; b`).
pub fn args_error(violations: &[String]) -> String {
    format!("invalid arguments: {}", violations.join("; "))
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

/// `validateArgs(spec, args)` (packages/core/tools json-schema.ts
/// `validateJsonSchemaValue`) for the JSON-schema subset the agentflow tools
/// declare: object, array, string, number, integer, boolean, null, enum,
/// required and `additionalProperties: false`.
pub fn validate_args(schema: &Value, value: &Value) -> Vec<String> {
    check_value(schema, value, "")
}

fn check_scalar(node: &Value, value: &Value, path: &str) -> Vec<String> {
    if let Some(allowed) = node.get("enum").and_then(Value::as_array) {
        if !allowed.contains(value) {
            return vec![format!(
                "\"{}\" must be one of {}",
                diagnostic_path(path),
                Value::Array(allowed.clone())
            )];
        }
    }
    Vec::new()
}

fn check_value(node: &Value, value: &Value, path: &str) -> Vec<String> {
    let at = diagnostic_path(path);
    match node.get("type").and_then(Value::as_str) {
        None => Vec::new(),
        Some("object") => {
            let Some(record) = value.as_object() else {
                return vec![format!("\"{at}\" must be an object")];
            };
            let empty = Map::new();
            let properties = node
                .get("properties")
                .and_then(Value::as_object)
                .unwrap_or(&empty);
            let mut violations = Vec::new();
            for key in node
                .get("required")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if !record.contains_key(key) {
                    violations.push(format!(
                        "missing required property \"{}\"",
                        property_path(path, key)
                    ));
                }
            }
            for (key, child) in properties {
                if let Some(entry) = record.get(key) {
                    violations.extend(check_value(child, entry, &property_path(path, key)));
                }
            }
            if node.get("additionalProperties") == Some(&Value::Bool(false)) {
                for key in record.keys() {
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
            let Some(items) = value.as_array() else {
                return vec![format!("\"{at}\" must be an array")];
            };
            let Some(schema) = node.get("items") else {
                return Vec::new();
            };
            items
                .iter()
                .enumerate()
                .flat_map(|(index, entry)| check_value(schema, entry, &format!("{path}[{index}]")))
                .collect()
        }
        Some("string") => match value {
            Value::String(_) => check_scalar(node, value, path),
            _ => vec![format!("\"{at}\" must be a string")],
        },
        Some("number") => match value {
            Value::Number(_) => check_scalar(node, value, path),
            _ => vec![format!("\"{at}\" must be a number")],
        },
        Some("integer") => match value.as_f64() {
            Some(number) if number.fract() == 0.0 => check_scalar(node, value, path),
            _ => vec![format!("\"{at}\" must be an integer")],
        },
        Some("boolean") => match value {
            Value::Bool(_) => check_scalar(node, value, path),
            _ => vec![format!("\"{at}\" must be a boolean")],
        },
        Some("null") => match value {
            Value::Null => check_scalar(node, value, path),
            _ => vec![format!("\"{at}\" must be null")],
        },
        Some(_) => Vec::new(),
    }
}
