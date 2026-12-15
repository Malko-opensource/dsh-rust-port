#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_fa6bc7d39d11::T_JobErrorCode as JobErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const JOB_ERROR_CODES: &[&str] = &["JOB_CONTROLLER_UNAVAILABLE", "JOB_NOT_FOUND", "JOB_FOREIGN_SESSION", "JOB_OWNER_NOT_LIVE", "JOB_OWNER_REGISTRY_UNAVAILABLE", "JOB_LIMIT_REACHED"];
pub(crate) fn init_JOB_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(JOB_ERROR_CODES) }
pub static C_JobError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/jobs/jobs/src/error.ts", "JobError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| JobError(&args[0], &args[1], cause)),
);
pub enum Tag_JobError {}
impl ClassTag for Tag_JobError { fn constructor() -> &'static NativeErrorConstructor { &C_JobError } }
pub type T_JobError<'a> = ClassInstance<'a, Tag_JobError>;
pub fn JobError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_JobError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("JobError"))),
        ],
    )
}
