#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ClientRuntimeRemoteError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/inspector/src/worker/bridge/runtime-rpc.ts", "ClientRuntimeRemoteError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| ClientRuntimeRemoteError(&args[0], &args[1])),
);
pub enum Tag_ClientRuntimeRemoteError {}
impl ClassTag for Tag_ClientRuntimeRemoteError { fn constructor() -> &'static NativeErrorConstructor { &C_ClientRuntimeRemoteError } }
pub type T_ClientRuntimeRemoteError<'a> = ClassInstance<'a, Tag_ClientRuntimeRemoteError>;
pub fn ClientRuntimeRemoteError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_ClientRuntimeRemoteError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
        ],
    )
}
