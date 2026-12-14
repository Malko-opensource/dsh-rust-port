#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_GlabUnavailableError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-gitlab/src/glab.ts", "GlabUnavailableError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GlabUnavailableError(args.first(), cause)),
);
pub enum Tag_GlabUnavailableError {}
impl ClassTag for Tag_GlabUnavailableError { fn constructor() -> &'static NativeErrorConstructor { &C_GlabUnavailableError } }
pub type T_GlabUnavailableError<'a> = ClassInstance<'a, Tag_GlabUnavailableError>;
pub fn GlabUnavailableError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GlabUnavailableError, message, cause, [
        ("name", Some(WireText::from("GlabUnavailableError"))),
    ])
}
pub static C_GlabTimeoutError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-gitlab/src/glab.ts", "GlabTimeoutError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GlabTimeoutError(args.first(), cause)),
);
pub enum Tag_GlabTimeoutError {}
impl ClassTag for Tag_GlabTimeoutError { fn constructor() -> &'static NativeErrorConstructor { &C_GlabTimeoutError } }
pub type T_GlabTimeoutError<'a> = ClassInstance<'a, Tag_GlabTimeoutError>;
pub fn GlabTimeoutError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GlabTimeoutError, message, cause, [
        ("name", Some(WireText::from("GlabTimeoutError"))),
    ])
}
pub static C_GlabOutputLimitError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/forge-gitlab/src/glab.ts", "GlabOutputLimitError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GlabOutputLimitError(args.first(), cause)),
);
pub enum Tag_GlabOutputLimitError {}
impl ClassTag for Tag_GlabOutputLimitError { fn constructor() -> &'static NativeErrorConstructor { &C_GlabOutputLimitError } }
pub type T_GlabOutputLimitError<'a> = ClassInstance<'a, Tag_GlabOutputLimitError>;
pub fn GlabOutputLimitError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GlabOutputLimitError, message, cause, [
        ("name", Some(WireText::from("GlabOutputLimitError"))),
    ])
}
