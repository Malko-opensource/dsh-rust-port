//! `ToolDefinition.output.schema` of the original's tools, as their
//! definitions normalize it (`valueSchemaSpecToJsonSchema`, packages/core/
//! tools/src/schema.ts). `fixtures/tool-output-schemas.json` is recorded
//! from the original: `dsh --profile sdk` with the sdk-default snapshot
//! composition and a plugin that writes `ctx.tools.getAll()`'s
//! `output.schema` per tool (rust-spine/tmpG/record). Keys are the tools'
//! default names; the schemas do not depend on configuration.
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn recorded() -> &'static Map<String, Value> {
    static RECORDED: OnceLock<Map<String, Value>> = OnceLock::new();
    RECORDED.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures/tool-output-schemas.json")).expect("recorded tool output schemas")
    })
}

/// The original's output schema of the tool `name` (its default name).
pub fn recorded_output_schema(name: &str) -> Option<Value> {
    recorded().get(name).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tool the port declares an output for has a recorded schema.
    #[test]
    fn the_recorded_schemas_cover_the_ported_tools() {
        let names: Vec<&str> = recorded().keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "apply_patch", "bash", "create_goal", "edit", "get_goal", "glob", "grep", "job_kill", "job_list",
                "job_output", "list_agents", "read", "send_message", "skill", "subagent", "subagent_fork",
                "todo_write", "update_goal", "wait_agent", "web_fetch", "web_search", "workflow", "write",
            ]
        );
        assert_eq!(recorded_output_schema("read").unwrap()["required"], serde_json::json!(["path", "offset", "lines", "totalLines"]));
    }

    /// Each schema renders the `ToolOutputMap` member of the original's
    /// recorded run_code SDK section (snapshots/sdk/desktop-ptc-context
    /// system-prompt.expected.md, `fixtures/tool-output-ts.json`).
    #[test]
    fn the_schemas_render_the_recorded_program_sdk_members() {
        let expected: Map<String, Value> =
            serde_json::from_str(include_str!("fixtures/tool-output-ts.json")).unwrap();
        assert_eq!(expected.len(), recorded().len());
        for (name, text) in &expected {
            let schema = recorded_output_schema(name).unwrap();
            assert_eq!(
                crate::plugins::ptc::registry::ts_types::json_schema_to_ts(&schema, 1),
                text.as_str().unwrap(),
                "{name}"
            );
        }
    }
}
