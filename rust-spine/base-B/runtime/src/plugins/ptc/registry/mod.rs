//! `@deepseek-ai/dsh-tool-registry-ptc` (packages/core/tool-registry-ptc):
//! the PTC tool registry whose one model-facing entry (`run_code`) runs a
//! program that calls the registry's tools as `tools.<name>(args)`.
//!
//! Ported here: the generated TypeScript SDK prompt (`ts-types.ts`
//! `jsonSchemaToTs`, `renderToolsSdk`), the program limits (`config.ts`) and
//! the error vocabulary (`errors.ts`). The registry itself (`index.ts`,
//! `ptc.ts`, `ptc-calls.ts`) needs host APIs the port's tools registry does
//! not have yet (spine asks, see [`MISSING_HOST_APIS`]); the plugin is
//! disabled in the original's bundles by default, and mounting it here fails
//! loudly with that list instead of registering a partial `run_code`.
pub mod ts_types;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::Context;
use serde_json::Value;

/// Program call limits (`Config`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Nested tool-call attempts per minute of resolved runtime timeout.
    pub max_sub_calls_per_minute: u64,
    /// Maximum overlapping concurrency-safe program subcalls.
    pub max_parallel_sub_calls: u64,
}

impl Config {
    pub fn parse(config: &Value) -> Result<Self, String> {
        let natural = |key: &str, default: u64| -> Result<u64, String> {
            match config.get(key) {
                None | Some(Value::Null) => Ok(default),
                Some(value) => match value.as_f64() {
                    Some(n) if n.fract() == 0.0 && n >= 1.0 => Ok(n as u64),
                    _ => Err(format!("expected integer >= 1 but got {value}")),
                },
            }
        };
        Ok(Self {
            max_sub_calls_per_minute: natural("maxSubCallsPerMinute", 1024)?,
            max_parallel_sub_calls: natural("maxParallelSubCalls", 10)?,
        })
    }
}

/// `ToolCallLimitExceededError` message.
pub fn tool_call_limit_message(limit: u64, call_number: u64, calls_per_minute: u64, tool_name: &str) -> String {
    format!(
        "{tool_name} exceeded its limit of {limit} tool calls ({calls_per_minute} per minute of its timeout); call {call_number} was not dispatched. The {tool_name} program may contain an infinite loop. Check loop termination or split the work into smaller {tool_name} calls."
    )
}

/// `CODE_RUN_ERROR_CODES`.
pub const CODE_RUN_ERROR_CODES: [&str; 2] = ["CODE_RUN_FAILED", "CODE_RUN_UNAVAILABLE"];

/// `PTC_ONLY_INSTRUCTION` for the `run_code` entry.
pub const PTC_ONLY_INSTRUCTION: &str = "`run_code` is the only tool you can call directly — a tool call naming any other tool fails. Reach every tool the SDK declares below from inside the program.";

/// Host APIs the registry needs that the port does not provide (spine asks).
pub const MISSING_HOST_APIS: &[&str] = &[
    "tools.setRoot(registry) (a scope-selected root registry replacing the model-facing tool list)",
    "a nested tool execution pipeline (ToolExecutionPipeline with exec.parent/rootCallId, pre/post policy and approval per sub-call)",
    "tool output schemas on ToolDefinition (definition.output.schema for the SDK declarations)",
    "ToolStep.declares(entry) and step-scoped prompt sections (systemPrompt text receiving the toolStep)",
    "the tools/ptc-dispatch-log waterfall and tool/ptc-dispatch(-start) session events",
];

/// The `@deepseek-ai/dsh-tool-registry-ptc` plugin: fails loudly until the
/// host APIs above exist.
pub struct ToolRegistryPtcPlugin;

impl Plugin for ToolRegistryPtcPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-registry-ptc"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "systemPrompt", "ptcRuntime"])
    }
    fn apply(&self, _ctx: &Context, config: Value) -> Result<(), String> {
        Config::parse(&config)?;
        Err(format!(
            "@deepseek-ai/dsh-tool-registry-ptc needs host APIs this build does not have yet: {}",
            MISSING_HOST_APIS.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::ts_types::{json_schema_to_ts, render_tools_sdk, ToolSdkSchema};
    use super::*;
    use crate::plugins::ptc::seam::PtcProgramFormat;
    use serde_json::json;

    #[test]
    fn json_schema_to_ts_maps_every_construct() {
        for (schema, expected) in [
            (json!({"type": "string"}), "string"),
            (json!({"type": "integer"}), "number"),
            (json!({"type": "null"}), "null"),
            (json!({"type": "string", "enum": ["a", "b"]}), "\"a\" | \"b\""),
            (json!({"type": "number", "enum": [1, 2]}), "1 | 2"),
            (json!({"type": "integer", "const": 2}), "2"),
            (json!({"type": "boolean", "const": true}), "true"),
            (json!({"type": "null", "const": null}), "null"),
            (json!({"type": "string", "enum": ["a", "b"], "const": "a"}), "\"a\""),
            (json!({"oneOf": [{"type": "string"}, {"type": "null"}]}), "string | null"),
            (json!({"type": "array", "items": {"type": "number"}}), "number[]"),
            (json!({"type": "array", "items": {"type": "string", "enum": ["x", "y"]}}), "(\"x\" | \"y\")[]"),
            (json!({"type": "array"}), "JsonValue[]"),
            (json!({"type": "object"}), "Record<string, JsonValue>"),
            (json!({"type": "object", "additionalProperties": false}), "Record<string, never>"),
            (json!({"type": "object", "properties": {}, "additionalProperties": false}), "Record<string, never>"),
            (
                json!({"type": "object", "additionalProperties": false, "properties": {"id": {"type": "integer"}, "label": {"type": "string"}}, "required": ["id"]}),
                "{\n  id: number;\n  label?: string;\n}",
            ),
            (json!({}), "JsonValue"),
            (json!({"oneOf": []}), "unknown"),
            (json!({"type": "object", "properties": 7}), "unknown"),
            (json!({"type": "string", "enum": []}), "unknown"),
            (json!({"type": "object", "properties": {"a": {"type": "string"}}, "required": [7]}), "unknown"),
            (Value::Null, "unknown"),
            (json!(42), "unknown"),
        ] {
            assert_eq!(json_schema_to_ts(&schema, 0), expected, "{schema}");
        }
        let rendered = json_schema_to_ts(&json!({"type": "object", "properties": {"glob": {"type": "string", "description": "a pattern like packages/*/tool-*/ over here"}}}), 0);
        assert!(rendered.contains(r"tool-*\/ over") && !rendered.contains("tool-*/ over"));
        let mut deep = json!({"type": "string"});
        for _ in 0..5000 {
            let mut node = serde_json::Map::new();
            node.insert("oneOf".into(), Value::Array(vec![deep, json!({"type": "null"})]));
            deep = Value::Object(node);
        }
        let rendered = json_schema_to_ts(&deep, 0);
        assert!(rendered.starts_with("string | null"));
        assert_eq!(rendered.len(), "string".len() + 5000 * " | null".len());
        std::mem::forget(deep); // Dropping a 5000-deep Value recurses.
    }

    #[test]
    fn sdk_rendering_matches_the_recorded_original() {
        let recorded: Value = serde_json::from_str(include_str!("../fixtures/sdk.json")).unwrap();
        for case in recorded["sdk"].as_array().unwrap() {
            let schemas: Vec<ToolSdkSchema> = case["schemas"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| ToolSdkSchema {
                    name: s["name"].as_str().unwrap().into(),
                    description: s["description"].as_str().unwrap().into(),
                    parameters: s["parameters"].clone(),
                    output: s["output"].clone(),
                })
                .collect();
            let format = if case["format"] == "scoped-repl" { PtcProgramFormat::ScopedRepl } else { PtcProgramFormat::FunctionBody };
            assert_eq!(render_tools_sdk(&schemas, format), case["text"].as_str().unwrap());
        }
        for case in recorded["ts"].as_array().unwrap() {
            assert_eq!(json_schema_to_ts(&case["schema"], 0), case["text"].as_str().unwrap(), "{}", case["schema"]);
        }
    }

    #[test]
    fn config_and_messages() {
        assert_eq!(Config::parse(&Value::Null).unwrap(), Config { max_sub_calls_per_minute: 1024, max_parallel_sub_calls: 10 });
        assert!(Config::parse(&json!({"maxParallelSubCalls": 0})).is_err());
        assert_eq!(
            tool_call_limit_message(2, 3, 1, "run_code"),
            "run_code exceeded its limit of 2 tool calls (1 per minute of its timeout); call 3 was not dispatched. The run_code program may contain an infinite loop. Check loop termination or split the work into smaller run_code calls."
        );
    }
}
