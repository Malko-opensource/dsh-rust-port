//! Delegation-depth accounting (packages/subagent/subagent/src/depth.ts):
//! the recursion budget a parent passes to its children.
use super::error::{SubagentError, SubagentErrorCode};
use serde_json::Value;

/// `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// `Number.isSafeInteger(value)`.
pub fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER
}

/// `delegationDepthOf(agent)`: the persisted header depth is the monotone
/// floor; a runtime `subagentDepth` may deepen it but never lower it.
/// `runtime` is the agent's `options.subagentDepth` as a JavaScript number.
pub fn delegation_depth_of(runtime: Option<f64>, header_depth: Option<u64>) -> Result<u64, SubagentError> {
    if let Some(runtime) = runtime {
        if !is_safe_integer(runtime) || runtime < 0.0 || (runtime == 0.0 && runtime.is_sign_negative()) {
            return Err(SubagentError::new(
                "agent subagentDepth must be a non-negative safe integer",
                SubagentErrorCode::InvalidDepth,
            ));
        }
    }
    Ok(header_depth.unwrap_or(0).max(runtime.map_or(0, |depth| depth as u64)))
}

/// `assertSubagentMaxDepth(maxDepth)`: a `TypeError` for a cap that cannot
/// represent an exact delegation depth.
pub fn assert_subagent_max_depth(max_depth: Option<&Value>) -> Result<(), String> {
    let Some(value) = max_depth else { return Ok(()) };
    let valid = value.as_f64().is_some_and(|depth| {
        is_safe_integer(depth) && depth >= 0.0 && !(depth == 0.0 && depth.is_sign_negative())
    }) && !value.is_string();
    if valid {
        Ok(())
    } else {
        Err("subagent maxDepth must be a non-negative safe integer".into())
    }
}
