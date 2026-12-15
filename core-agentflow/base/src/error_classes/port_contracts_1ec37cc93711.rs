#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ToolCompositionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/core/tools/src/contracts.ts", "ToolCompositionError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 1).then(|| ToolCompositionError(&args[0])),
);
pub enum Tag_ToolCompositionError {}
impl ClassTag for Tag_ToolCompositionError { fn constructor() -> &'static NativeErrorConstructor { &C_ToolCompositionError } }
pub type T_ToolCompositionError<'a> = ClassInstance<'a, Tag_ToolCompositionError>;
pub fn ToolCompositionError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_ToolCompositionError, true,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("INVALID_TOOL_COMPOSITION"))),
            ("name", Some(WireText::from("ToolCompositionError"))),
        ],
    )
}
