#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_PlatformAuthError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/account/deepseek-account/src/protocol.ts", "PlatformAuthError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| PlatformAuthError(&args[0])),
);
pub enum Tag_PlatformAuthError {}
impl ClassTag for Tag_PlatformAuthError { fn constructor() -> &'static NativeErrorConstructor { &C_PlatformAuthError } }
pub type T_PlatformAuthError<'a> = ClassInstance<'a, Tag_PlatformAuthError>;
pub fn PlatformAuthError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_PlatformAuthError, false,
        join_text([WireText::from("account: "), p0.clone()]), None,
        [
            ("code", Some(p0.clone())),
        ],
    )
}
pub static C_AccountUnauthorizedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/account/deepseek-account/src/protocol.ts", "AccountUnauthorizedError", &super::port_protocol_b052a20e0dcd::C_PlatformAuthError,
    |args, _cause| (args.len() == 0).then(|| AccountUnauthorizedError()),
);
pub enum Tag_AccountUnauthorizedError {}
impl ClassTag for Tag_AccountUnauthorizedError { fn constructor() -> &'static NativeErrorConstructor { &C_AccountUnauthorizedError } }
pub type T_AccountUnauthorizedError<'a> = ClassInstance<'a, Tag_AccountUnauthorizedError>;
pub fn AccountUnauthorizedError() -> NativeError {
    NativeError::registered(
        &C_AccountUnauthorizedError, false,
        join_text([WireText::from("account: "), WireText::from("expired")]), None,
        [
            ("code", Some(WireText::from("expired"))),
        ],
    )
}
