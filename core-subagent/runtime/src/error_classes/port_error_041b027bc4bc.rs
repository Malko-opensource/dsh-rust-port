#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_041b027bc4bc::T_RalphErrorCode as RalphErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const RALPH_ERROR_CODES: &[&str] = &["RALPH_PROVIDER_UNAVAILABLE", "RALPH_PROVIDER_UNSUPPORTED", "RALPH_WORKFLOW_FAILED", "RALPH_INVALID_RESULT", "RALPH_ROUND_FAILED"];
pub(crate) fn init_RALPH_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(RALPH_ERROR_CODES) }
pub static C_RalphError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/tool-ralph/src/error.ts", "RalphError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| RalphError(&args[0], &args[1], cause)),
);
pub enum Tag_RalphError {}
impl ClassTag for Tag_RalphError { fn constructor() -> &'static NativeErrorConstructor { &C_RalphError } }
pub type T_RalphError<'a> = ClassInstance<'a, Tag_RalphError>;
pub fn RalphError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_RalphError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("RalphError"))),
        ],
    )
}
