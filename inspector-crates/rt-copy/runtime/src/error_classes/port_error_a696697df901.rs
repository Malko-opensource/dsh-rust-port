#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_a696697df901::T_WorkingDirectoryErrorCode as WorkingDirectoryErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const WORKING_DIRECTORY_ERROR_CODES: &[&str] = &["WORKING_DIRECTORY_INVALID", "WORKING_DIRECTORY_NOT_FOUND", "WORKING_DIRECTORY_UNAVAILABLE"];
pub(crate) fn init_WORKING_DIRECTORY_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(WORKING_DIRECTORY_ERROR_CODES) }
pub static C_WorkingDirectoryError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/working-directory/src/error.ts", "WorkingDirectoryError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| WorkingDirectoryError(&args[0], &args[1], cause)),
);
pub enum Tag_WorkingDirectoryError {}
impl ClassTag for Tag_WorkingDirectoryError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkingDirectoryError } }
pub type T_WorkingDirectoryError<'a> = ClassInstance<'a, Tag_WorkingDirectoryError>;
pub fn WorkingDirectoryError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_WorkingDirectoryError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("WorkingDirectoryError"))),
        ],
    )
}
