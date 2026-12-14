#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_2d80efd39f97::T_CuaDriverErrorCode as CuaDriverErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const CUA_DRIVER_ERROR_CODES: &[&str] = &["CUA_DRIVER_FAILED", "CUA_DRIVER_INVALID_RESULT"];
pub(crate) fn init_CUA_DRIVER_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(CUA_DRIVER_ERROR_CODES) }
pub static C_CuaDriverError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/computer-use-cua-driver-native/src/error.ts", "CuaDriverError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| CuaDriverError(&args[0], &args[1], cause)),
);
pub enum Tag_CuaDriverError {}
impl ClassTag for Tag_CuaDriverError { fn constructor() -> &'static NativeErrorConstructor { &C_CuaDriverError } }
pub type T_CuaDriverError<'a> = ClassInstance<'a, Tag_CuaDriverError>;
pub fn CuaDriverError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_CuaDriverError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("CuaDriverError"))),
        ],
    )
}
