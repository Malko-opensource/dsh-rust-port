#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_fork_errors_261df282cb45::T_LiveshareForkDeniedCode as LiveshareForkDeniedCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const LIVESHARE_FORK_DENIED_CODES: &[&str] = &["FORK_LIMITS_UNINSTALLED", "FORK_CHILD_UNKNOWN", "FORK_CHILD_MISMATCH", "FORK_TOOL_NOT_PERMITTED", "FORK_PATHS_UNKNOWN"];
pub(crate) fn init_LIVESHARE_FORK_DENIED_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(LIVESHARE_FORK_DENIED_CODES) }
pub static C_LiveshareForkDeniedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/liveshare/src/host/fork-errors.ts", "LiveshareForkDeniedError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 2).then(|| LiveshareForkDeniedError(&args[0], &args[1])),
);
pub enum Tag_LiveshareForkDeniedError {}
impl ClassTag for Tag_LiveshareForkDeniedError { fn constructor() -> &'static NativeErrorConstructor { &C_LiveshareForkDeniedError } }
pub type T_LiveshareForkDeniedError<'a> = ClassInstance<'a, Tag_LiveshareForkDeniedError>;
pub fn LiveshareForkDeniedError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_LiveshareForkDeniedError, true,
        p0.clone(), None,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("LiveshareForkDeniedError"))),
        ],
    )
}
