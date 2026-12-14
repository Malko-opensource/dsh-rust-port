#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_GhUnavailableError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-github/src/gh.ts", "GhUnavailableError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GhUnavailableError(args.first(), cause)),
);
pub enum Tag_GhUnavailableError {}
impl ClassTag for Tag_GhUnavailableError { fn constructor() -> &'static NativeErrorConstructor { &C_GhUnavailableError } }
pub type T_GhUnavailableError<'a> = ClassInstance<'a, Tag_GhUnavailableError>;
pub fn GhUnavailableError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GhUnavailableError, message, cause, [
        ("name", Some(WireText::from("GhUnavailableError"))),
    ])
}
pub static C_GhTimeoutError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-github/src/gh.ts", "GhTimeoutError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GhTimeoutError(args.first(), cause)),
);
pub enum Tag_GhTimeoutError {}
impl ClassTag for Tag_GhTimeoutError { fn constructor() -> &'static NativeErrorConstructor { &C_GhTimeoutError } }
pub type T_GhTimeoutError<'a> = ClassInstance<'a, Tag_GhTimeoutError>;
pub fn GhTimeoutError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GhTimeoutError, message, cause, [
        ("name", Some(WireText::from("GhTimeoutError"))),
    ])
}
pub static C_GhOutputLimitError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-github/src/gh.ts", "GhOutputLimitError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GhOutputLimitError(args.first(), cause)),
);
pub enum Tag_GhOutputLimitError {}
impl ClassTag for Tag_GhOutputLimitError { fn constructor() -> &'static NativeErrorConstructor { &C_GhOutputLimitError } }
pub type T_GhOutputLimitError<'a> = ClassInstance<'a, Tag_GhOutputLimitError>;
pub fn GhOutputLimitError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GhOutputLimitError, message, cause, [
        ("name", Some(WireText::from("GhOutputLimitError"))),
    ])
}
