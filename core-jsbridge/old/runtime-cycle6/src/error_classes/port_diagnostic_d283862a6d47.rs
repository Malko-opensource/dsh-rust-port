#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_diagnostic_d283862a6d47::T_McpLocalErrorCode as McpLocalErrorCode;
pub use crate::contracts::port_diagnostic_d283862a6d47::T_McpToolErrorCode as McpToolErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const MCP_LOCAL_ERROR_CODES: &[&str] = &["MCP_CONNECTION_CLOSED", "MCP_TIMEOUT", "MCP_CREDENTIALS_UNAVAILABLE", "MCP_CREDENTIAL_NOT_FOUND", "MCP_INSTRUCTIONS_TOO_LARGE", "MCP_TOOL_REGISTRATION_FAILED", "MCP_AUTHORIZATION_REQUIRED", "MCP_OAUTH_FAILED"];
pub(crate) fn init_MCP_LOCAL_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(MCP_LOCAL_ERROR_CODES) }
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const MCP_TOOL_ERROR_CODES: &[&str] = &["MCP_TOOL_ERROR", "MCP_UNSUPPORTED_TASK_EXECUTION", "MCP_INVALID_RESULT", "MCP_CONNECTION_CLOSED", "MCP_TIMEOUT", "MCP_SERVER_UNAVAILABLE", "MCP_REQUEST_FAILED"];
pub(crate) fn init_MCP_TOOL_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(MCP_TOOL_ERROR_CODES) }
pub static C_McpLocalError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/mcp/mcp-client/src/diagnostic.ts", "McpLocalError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| McpLocalError(&args[0], &args[1], cause)),
);
pub enum Tag_McpLocalError {}
impl ClassTag for Tag_McpLocalError { fn constructor() -> &'static NativeErrorConstructor { &C_McpLocalError } }
pub type T_McpLocalError<'a> = ClassInstance<'a, Tag_McpLocalError>;
pub fn McpLocalError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_McpLocalError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("McpLocalError"))),
        ],
    )
}
pub static C_McpToolError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/mcp/mcp-client/src/diagnostic.ts", "McpToolError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| McpToolError(&args[0], &args[1], cause)),
);
pub enum Tag_McpToolError {}
impl ClassTag for Tag_McpToolError { fn constructor() -> &'static NativeErrorConstructor { &C_McpToolError } }
pub type T_McpToolError<'a> = ClassInstance<'a, Tag_McpToolError>;
pub fn McpToolError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_McpToolError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("McpToolError"))),
        ],
    )
}
