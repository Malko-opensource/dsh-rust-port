#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_WorkspaceUnknownSessionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/workspace/workspace/src/index.ts", "WorkspaceUnknownSessionError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| WorkspaceUnknownSessionError(&args[0], &args[1])),
);
pub enum Tag_WorkspaceUnknownSessionError {}
impl ClassTag for Tag_WorkspaceUnknownSessionError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkspaceUnknownSessionError } }
pub type T_WorkspaceUnknownSessionError<'a> = ClassInstance<'a, Tag_WorkspaceUnknownSessionError>;
pub fn WorkspaceUnknownSessionError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_WorkspaceUnknownSessionError, false,
        join_text([WireText::from("cannot "), p1.clone(), WireText::from(" session '"), p0.clone(), WireText::from("': live sessions and session persistence hold no such session")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("WorkspaceUnknownSessionError"))),
        ],
    )
}
pub static C_WorkspaceArchivedSessionPinError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/workspace/workspace/src/index.ts", "WorkspaceArchivedSessionPinError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| WorkspaceArchivedSessionPinError(&args[0])),
);
pub enum Tag_WorkspaceArchivedSessionPinError {}
impl ClassTag for Tag_WorkspaceArchivedSessionPinError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkspaceArchivedSessionPinError } }
pub type T_WorkspaceArchivedSessionPinError<'a> = ClassInstance<'a, Tag_WorkspaceArchivedSessionPinError>;
pub fn WorkspaceArchivedSessionPinError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_WorkspaceArchivedSessionPinError, false,
        join_text([WireText::from("cannot pin session '"), p0.clone(), WireText::from("': the session is archived")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("name", Some(WireText::from("WorkspaceArchivedSessionPinError"))),
        ],
    )
}
pub static C_WorkspaceOrderInvalidError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/workspace/workspace/src/index.ts", "WorkspaceOrderInvalidError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| WorkspaceOrderInvalidError(&args[0])),
);
pub enum Tag_WorkspaceOrderInvalidError {}
impl ClassTag for Tag_WorkspaceOrderInvalidError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkspaceOrderInvalidError } }
pub type T_WorkspaceOrderInvalidError<'a> = ClassInstance<'a, Tag_WorkspaceOrderInvalidError>;
pub fn WorkspaceOrderInvalidError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_WorkspaceOrderInvalidError, false,
        join_text([WireText::from("cannot reorder unknown workspace '"), p0.clone(), WireText::from("'")]), None,
        [
            ("workspaceId", Some(p0.clone())),
            ("name", Some(WireText::from("WorkspaceOrderInvalidError"))),
        ],
    )
}
