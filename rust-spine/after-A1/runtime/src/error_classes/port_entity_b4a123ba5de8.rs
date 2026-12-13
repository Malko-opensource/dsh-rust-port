#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_WorkspaceMoveInvalidError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/workspace/workspace/src/entity.ts", "WorkspaceMoveInvalidError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| WorkspaceMoveInvalidError(&args[0])),
);
pub enum Tag_WorkspaceMoveInvalidError {}
impl ClassTag for Tag_WorkspaceMoveInvalidError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkspaceMoveInvalidError } }
pub type T_WorkspaceMoveInvalidError<'a> = ClassInstance<'a, Tag_WorkspaceMoveInvalidError>;
pub fn WorkspaceMoveInvalidError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_WorkspaceMoveInvalidError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("WorkspaceMoveInvalidError"))),
        ],
    )
}
