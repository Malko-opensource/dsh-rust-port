#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_78d2b4473c8e::T_WorkspaceDependencyErrorCode as WorkspaceDependencyErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const WORKSPACE_DEPENDENCY_ERROR_CODES: &[&str] = &["WORKSPACE_DEPENDENCY_INVALID_PAYLOAD", "WORKSPACE_DEPENDENCY_UNSUPPORTED_PLATFORM", "WORKSPACE_DEPENDENCY_PREPARATION_FAILED"];
pub(crate) fn init_WORKSPACE_DEPENDENCY_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(WORKSPACE_DEPENDENCY_ERROR_CODES) }
pub static C_WorkspaceDependencyError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/skill/tool-workspace-dependencies/src/error.ts", "WorkspaceDependencyError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| WorkspaceDependencyError(&args[0], &args[1], cause)),
);
pub enum Tag_WorkspaceDependencyError {}
impl ClassTag for Tag_WorkspaceDependencyError { fn constructor() -> &'static NativeErrorConstructor { &C_WorkspaceDependencyError } }
pub type T_WorkspaceDependencyError<'a> = ClassInstance<'a, Tag_WorkspaceDependencyError>;
pub fn WorkspaceDependencyError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_WorkspaceDependencyError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("WorkspaceDependencyError"))),
        ],
    )
}
