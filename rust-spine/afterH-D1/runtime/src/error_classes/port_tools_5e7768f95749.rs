#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_McpToolRegistrationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/mcp/mcp-client/src/tools.ts", "McpToolRegistrationError", &super::port_diagnostic_d283862a6d47::C_McpLocalError,
    |args, cause| (args.len() == 1).then(|| McpToolRegistrationError(&args[0], cause)),
);
pub enum Tag_McpToolRegistrationError {}
impl ClassTag for Tag_McpToolRegistrationError { fn constructor() -> &'static NativeErrorConstructor { &C_McpToolRegistrationError } }
pub type T_McpToolRegistrationError<'a> = ClassInstance<'a, Tag_McpToolRegistrationError>;
pub fn McpToolRegistrationError(p0: &WireText, p1: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_McpToolRegistrationError, true,
        p0.clone(), p1,
        [
            ("code", Some(WireText::from("MCP_TOOL_REGISTRATION_FAILED"))),
            ("name", Some(WireText::from("McpLocalError"))),
        ],
    )
}
