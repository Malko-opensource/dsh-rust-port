#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_876482762cf7::T_SubagentErrorCode as SubagentErrorCode;
pub static C_SubagentError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/subagent/subagent/src/error.ts", "SubagentError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SubagentError(&args[0], &args[1], cause)),
);
pub enum Tag_SubagentError {}
impl ClassTag for Tag_SubagentError { fn constructor() -> &'static NativeErrorConstructor { &C_SubagentError } }
pub type T_SubagentError<'a> = ClassInstance<'a, Tag_SubagentError>;
pub fn SubagentError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SubagentError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SubagentError"))),
        ],
    )
}
