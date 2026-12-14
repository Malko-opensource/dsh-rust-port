#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_RpcNotSentError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/environment/src/protocol.ts", "RpcNotSentError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| RpcNotSentError(args.first(), cause)),
);
pub enum Tag_RpcNotSentError {}
impl ClassTag for Tag_RpcNotSentError { fn constructor() -> &'static NativeErrorConstructor { &C_RpcNotSentError } }
pub type T_RpcNotSentError<'a> = ClassInstance<'a, Tag_RpcNotSentError>;
pub fn RpcNotSentError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_RpcNotSentError, message, cause, [
        ("name", Some(WireText::from("RpcNotSentError"))),
    ])
}
pub static C_RpcDisconnectedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/environment/src/protocol.ts", "RpcDisconnectedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 0).then(|| RpcDisconnectedError()),
);
pub enum Tag_RpcDisconnectedError {}
impl ClassTag for Tag_RpcDisconnectedError { fn constructor() -> &'static NativeErrorConstructor { &C_RpcDisconnectedError } }
pub type T_RpcDisconnectedError<'a> = ClassInstance<'a, Tag_RpcDisconnectedError>;
pub fn RpcDisconnectedError() -> NativeError {
    NativeError::registered(
        &C_RpcDisconnectedError, false,
        WireText::from("Execution environment peer disconnected; the outcome of pending requests is unknown"), None,
        [
            ("name", Some(WireText::from("RpcDisconnectedError"))),
        ],
    )
}
