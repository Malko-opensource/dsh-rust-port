#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_AcpMcpConfigError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/acp/acp/src/mcp.ts", "AcpMcpConfigError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| AcpMcpConfigError(&args[0])),
);
pub enum Tag_AcpMcpConfigError {}
impl ClassTag for Tag_AcpMcpConfigError { fn constructor() -> &'static NativeErrorConstructor { &C_AcpMcpConfigError } }
pub type T_AcpMcpConfigError<'a> = ClassInstance<'a, Tag_AcpMcpConfigError>;
pub fn AcpMcpConfigError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_AcpMcpConfigError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("AcpMcpConfigError"))),
        ],
    )
}
