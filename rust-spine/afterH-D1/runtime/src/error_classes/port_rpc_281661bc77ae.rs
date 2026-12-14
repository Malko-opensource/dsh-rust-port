#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_InspectorQueryRemoteError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/inspector/src/shared/bridge/rpc.ts", "InspectorQueryRemoteError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| InspectorQueryRemoteError(&args[0], &args[1])),
);
pub enum Tag_InspectorQueryRemoteError {}
impl ClassTag for Tag_InspectorQueryRemoteError { fn constructor() -> &'static NativeErrorConstructor { &C_InspectorQueryRemoteError } }
pub type T_InspectorQueryRemoteError<'a> = ClassInstance<'a, Tag_InspectorQueryRemoteError>;
pub fn InspectorQueryRemoteError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_InspectorQueryRemoteError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
        ],
    )
}
