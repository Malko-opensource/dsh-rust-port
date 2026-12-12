<<<<
use crate::plugin_host::registries::tools::ToolOutcome;
====
use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolOutcome};
>>>>
<<<<
/// A successful result rendered as one text block.
====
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
>>>>
