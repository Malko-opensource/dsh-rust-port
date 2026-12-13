#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SessionFormatError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-format/src/error.ts", "SessionFormatError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| SessionFormatError(args.first(), cause)),
);
pub enum Tag_SessionFormatError {}
impl ClassTag for Tag_SessionFormatError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionFormatError } }
pub type T_SessionFormatError<'a> = ClassInstance<'a, Tag_SessionFormatError>;
pub fn SessionFormatError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_SessionFormatError, message, cause, [
        ("name", Some(WireText::from("SessionFormatError"))),
    ])
}
pub static C_SessionFormatUnsupportedMigrationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-format/src/error.ts", "SessionFormatUnsupportedMigrationError", &C_SessionFormatError,
    |args, cause| (args.len() <= 1).then(|| SessionFormatUnsupportedMigrationError(args.first(), cause)),
);
pub enum Tag_SessionFormatUnsupportedMigrationError {}
impl ClassTag for Tag_SessionFormatUnsupportedMigrationError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionFormatUnsupportedMigrationError } }
pub type T_SessionFormatUnsupportedMigrationError<'a> = ClassInstance<'a, Tag_SessionFormatUnsupportedMigrationError>;
pub fn SessionFormatUnsupportedMigrationError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_SessionFormatUnsupportedMigrationError, message, cause, [
        ("name", Some(WireText::from("SessionFormatUnsupportedMigrationError"))),
    ])
}
