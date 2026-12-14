#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_errors_8d26b93b3f54::T_CodeRunErrorCode as CodeRunErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const CODE_RUN_ERROR_CODES: &[&str] = &["CODE_RUN_FAILED", "CODE_RUN_UNAVAILABLE"];
pub(crate) fn init_CODE_RUN_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(CODE_RUN_ERROR_CODES) }
pub static C_CodeResetFailedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/core/tool-registry-ptc/src/errors.ts", "CodeResetFailedError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 1).then(|| CodeResetFailedError(&args[0])),
);
pub enum Tag_CodeResetFailedError {}
impl ClassTag for Tag_CodeResetFailedError { fn constructor() -> &'static NativeErrorConstructor { &C_CodeResetFailedError } }
pub type T_CodeResetFailedError<'a> = ClassInstance<'a, Tag_CodeResetFailedError>;
pub fn CodeResetFailedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_CodeResetFailedError, true,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("CODE_RESET_FAILED"))),
            ("name", Some(WireText::from("CodeResetFailedError"))),
        ],
    )
}
