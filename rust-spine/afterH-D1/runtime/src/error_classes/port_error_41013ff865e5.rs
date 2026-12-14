#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_41013ff865e5::T_StorageErrorCode as StorageErrorCode;
pub static C_StorageError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/storage/storage/src/error.ts", "StorageError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| StorageError(&args[0], &args[1], cause)),
);
pub enum Tag_StorageError {}
impl ClassTag for Tag_StorageError { fn constructor() -> &'static NativeErrorConstructor { &C_StorageError } }
pub type T_StorageError<'a> = ClassInstance<'a, Tag_StorageError>;
pub fn StorageError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_StorageError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("StorageError"))),
        ],
    )
}
