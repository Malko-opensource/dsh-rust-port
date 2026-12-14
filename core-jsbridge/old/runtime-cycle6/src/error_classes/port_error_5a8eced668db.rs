#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_5a8eced668db::T_SubprocessErrorCode as SubprocessErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const SUBPROCESS_ERROR_CODES: &[&str] = &["SUBPROCESS_INVALID_ARGV", "SUBPROCESS_EXECUTABLE_NOT_FOUND", "SUBPROCESS_SPAWN_NOT_FOUND", "SUBPROCESS_SPAWN_FAILED", "SUBPROCESS_RUNNER_FAILED", "SUBPROCESS_RUNNER_IPC_FAILED", "SUBPROCESS_PTY_UNAVAILABLE"];
pub(crate) fn init_SUBPROCESS_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(SUBPROCESS_ERROR_CODES) }
pub static C_SubprocessError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/subprocess/subprocess/src/error.ts", "SubprocessError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SubprocessError(&args[0], &args[1], cause)),
);
pub enum Tag_SubprocessError {}
impl ClassTag for Tag_SubprocessError { fn constructor() -> &'static NativeErrorConstructor { &C_SubprocessError } }
pub type T_SubprocessError<'a> = ClassInstance<'a, Tag_SubprocessError>;
pub fn SubprocessError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SubprocessError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SubprocessError"))),
        ],
    )
}
pub static C_SubprocessExecutableNotFoundError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/subprocess/subprocess/src/error.ts", "SubprocessExecutableNotFoundError", &super::port_error_5a8eced668db::C_SubprocessError,
    |args, cause| (args.len() == 1).then(|| SubprocessExecutableNotFoundError(&args[0], cause)),
);
pub enum Tag_SubprocessExecutableNotFoundError {}
impl ClassTag for Tag_SubprocessExecutableNotFoundError { fn constructor() -> &'static NativeErrorConstructor { &C_SubprocessExecutableNotFoundError } }
pub type T_SubprocessExecutableNotFoundError<'a> = ClassInstance<'a, Tag_SubprocessExecutableNotFoundError>;
pub fn SubprocessExecutableNotFoundError(p0: &WireText, p1: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SubprocessExecutableNotFoundError, true,
        p0.clone(), p1,
        [
            ("code", Some(WireText::from("SUBPROCESS_EXECUTABLE_NOT_FOUND"))),
            ("name", Some(WireText::from("SubprocessExecutableNotFoundError"))),
        ],
    )
}
