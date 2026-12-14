#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_run_6157e4d5fc20::T_OarFailureCode as OarFailureCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const OAR_FAILURE_CODES: &[&str] = &["OAR_INVALID_TASK", "OAR_RUNTIME_UNAVAILABLE", "OAR_START_FAILED", "OAR_TURN_FAILED", "OAR_ABORT_FAILED", "OAR_DISPOSE_FAILED"];
pub(crate) fn init_OAR_FAILURE_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(OAR_FAILURE_CODES) }
pub static C_OarFailure: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/subagent-oar/src/run.ts", "OarFailure", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| OarFailure(&args[0], &args[1], cause)),
);
pub enum Tag_OarFailure {}
impl ClassTag for Tag_OarFailure { fn constructor() -> &'static NativeErrorConstructor { &C_OarFailure } }
pub type T_OarFailure<'a> = ClassInstance<'a, Tag_OarFailure>;
pub fn OarFailure(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_OarFailure, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("OarFailure"))),
        ],
    )
}
