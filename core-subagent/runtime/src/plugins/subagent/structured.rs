//! The `structured_output` tool a child with an output schema reports its
//! result through (packages/subagent/subagent/src/structured.ts).
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{ChildScope, ScopedTool, ToolExec};
use super::json_schema::validate;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const STRUCTURED_OUTPUT_TOOL: &str = "structured_output";

pub const STRUCTURED_OUTPUT_INSTRUCTION: &str = "When you have your final answer, you MUST report it by calling the `structured_output` tool with arguments matching its parameter schema exactly. Do not finish with a plain text answer: only the tool call counts as your result.";

const STRUCTURED_OUTPUT_DESCRIPTION: &str = "Report your final structured result. Call this exactly once, when your answer is complete; the arguments must match this tool's parameter schema exactly.";

#[derive(Default)]
struct StructuredState {
    /// Executions whose arguments validated, by token.
    staged: HashMap<u64, Value>,
    /// A nested submission waiting for its enclosing execution: (parent token, value).
    pending: Option<(u64, Value)>,
    captured: Option<Value>,
}

/// `StructuredAttachment`: what the manager reads back.
pub struct StructuredAttachment {
    state: Arc<Mutex<StructuredState>>,
}

impl StructuredAttachment {
    /// Whether the child may still receive input.
    pub fn accepts_input(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.staged.is_empty() && state.pending.is_none() && state.captured.is_none()
    }

    /// The captured value, once a submission completed successfully.
    pub fn captured(&self) -> Option<Value> {
        self.state.lock().unwrap().captured.clone()
    }
}

/// `attachStructuredRuntime(childCtx, schema, canComplete)`.
pub fn attach_structured_runtime(
    scope: &Arc<dyn ChildScope>,
    schema: &Value,
    can_complete: Arc<dyn Fn() -> Result<bool, Failure> + Send + Sync>,
) -> Result<Arc<StructuredAttachment>, Failure> {
    let state = Arc::new(Mutex::new(StructuredState::default()));
    let execute_state = state.clone();
    let execute_schema = schema.clone();
    scope.register_tool(ScopedTool {
        name: STRUCTURED_OUTPUT_TOOL.into(),
        description: STRUCTURED_OUTPUT_DESCRIPTION.into(),
        parameters: schema.clone(),
        output_schema: json!({
            "type": "object",
            "properties": { "recorded": { "type": "boolean", "const": true } },
            "required": ["recorded"],
            "additionalProperties": false,
        }),
        render: vec![json!({ "type": "text", "text": "Structured output recorded." })],
        execute: Arc::new(move |args: Value, exec: &ToolExec| {
            let violations = validate(&execute_schema, &args, "value");
            if !violations.is_empty() {
                return Err(Failure::ToolArgs(violations));
            }
            if !can_complete()? {
                return Err(SubagentError::new(
                    "Process pending messages before submitting structured output.",
                    SubagentErrorCode::StructuredOutputPendingInput,
                )
                .into());
            }
            execute_state.lock().unwrap().staged.insert(exec.token, args);
            (exec.conclude_turn)();
            Ok(json!({ "recorded": true }))
        }),
    })?;
    scope.section(
        &format!("tool:{STRUCTURED_OUTPUT_TOOL}"),
        "STRUCTURED_OUTPUT",
        STRUCTURED_OUTPUT_INSTRUCTION,
    )?;
    let guard_state = state.clone();
    scope.guard(Arc::new(move |exec: &ToolExec| {
        let state = guard_state.lock().unwrap();
        if state.captured.is_none() && state.pending.is_none() {
            None
        } else {
            Some(format!(
                "structured output already recorded: the run is complete, so `{}` is not executed",
                exec.name
            ))
        }
    }))?;
    let result_state = state.clone();
    scope.on_tool_result(Arc::new(move |exec: &ToolExec, is_error: bool| {
        let mut state = result_state.lock().unwrap();
        if exec.name == STRUCTURED_OUTPUT_TOOL {
            let Some(value) = state.staged.remove(&exec.token) else { return };
            if is_error {
                return;
            }
            match exec.parent {
                None => {
                    if state.captured.is_none() {
                        state.captured = Some(value);
                    }
                }
                Some(parent) => {
                    if state.captured.is_none() && state.pending.is_none() {
                        state.pending = Some((parent, value));
                    }
                }
            }
            return;
        }
        if state.pending.as_ref().map(|(parent, _)| *parent) != Some(exec.token) {
            return;
        }
        let (_, value) = state.pending.take().expect("pending submission");
        if !is_error && state.captured.is_none() {
            state.captured = Some(value);
        }
    }))?;
    Ok(Arc::new(StructuredAttachment { state }))
}
