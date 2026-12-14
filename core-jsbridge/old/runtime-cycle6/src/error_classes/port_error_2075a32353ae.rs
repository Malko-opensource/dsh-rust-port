#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_2075a32353ae::T_OfficeToolErrorCode as OfficeToolErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const OFFICE_TOOL_ERROR_CODES: &[&str] = &["OFFICE_UNAVAILABLE", "OFFICE_BUSY", "OFFICE_INPUT_TOO_LARGE", "OFFICE_OUTPUT_TOO_LARGE", "OFFICE_INVALID_DOCUMENT", "OFFICE_UNSUPPORTED_FORMAT", "OFFICE_INVALID_REQUEST", "OFFICE_INVALID_OUTPUT", "OFFICE_TIMEOUT", "OFFICE_SOURCE_CHANGED", "OFFICE_CONVERSION_FAILED", "OFFICE_UNSUPPORTED_REMOTE_WORKSPACE", "MODEL_DOES_NOT_SUPPORT_IMAGES"];
pub(crate) fn init_OFFICE_TOOL_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(OFFICE_TOOL_ERROR_CODES) }
pub static C_OfficeToolError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/document/tool-document/src/error.ts", "OfficeToolError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| OfficeToolError(&args[0], &args[1], cause)),
);
pub enum Tag_OfficeToolError {}
impl ClassTag for Tag_OfficeToolError { fn constructor() -> &'static NativeErrorConstructor { &C_OfficeToolError } }
pub type T_OfficeToolError<'a> = ClassInstance<'a, Tag_OfficeToolError>;
pub fn OfficeToolError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_OfficeToolError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("OfficeToolError"))),
        ],
    )
}
