#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_2e0651680c30::T_SessionTitleAutomaticMode as SessionTitleAutomaticMode;
pub static C_SessionTitleInvalidError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-title/src/index.ts", "SessionTitleInvalidError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| SessionTitleInvalidError(args.first(), cause)),
);
pub enum Tag_SessionTitleInvalidError {}
impl ClassTag for Tag_SessionTitleInvalidError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionTitleInvalidError } }
pub type T_SessionTitleInvalidError<'a> = ClassInstance<'a, Tag_SessionTitleInvalidError>;
pub fn SessionTitleInvalidError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_SessionTitleInvalidError, message, cause, [
        ("name", Some(WireText::from("SessionTitleInvalidError"))),
    ])
}
