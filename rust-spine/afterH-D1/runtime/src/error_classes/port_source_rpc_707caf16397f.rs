#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ClientSourceRemoteError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/inspector/src/worker/bridge/source-rpc.ts", "ClientSourceRemoteError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| ClientSourceRemoteError(&args[0], &args[1])),
);
pub enum Tag_ClientSourceRemoteError {}
impl ClassTag for Tag_ClientSourceRemoteError { fn constructor() -> &'static NativeErrorConstructor { &C_ClientSourceRemoteError } }
pub type T_ClientSourceRemoteError<'a> = ClassInstance<'a, Tag_ClientSourceRemoteError>;
pub fn ClientSourceRemoteError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_ClientSourceRemoteError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
        ],
    )
}
