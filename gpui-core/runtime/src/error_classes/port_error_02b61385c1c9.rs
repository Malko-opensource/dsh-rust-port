#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_02b61385c1c9::T_WorktreeErrorCode as WorktreeErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const WORKTREE_ERROR_CODES: &[&str] = &["WORKTREE_INVALID_ARGUMENT", "WORKTREE_ALREADY_EXISTS", "WORKTREE_LOCKED", "WORKTREE_NOT_FOUND", "WORKTREE_NOT_ENTERED", "WORKTREE_COMMAND_FAILED", "WORKTREE_OUTPUT_TOO_LARGE", "WORKTREE_TIMEOUT", "WORKTREE_UNAVAILABLE"];
pub(crate) fn init_WORKTREE_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(WORKTREE_ERROR_CODES) }
pub static C_WorktreeError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/worktree/src/error.ts", "WorktreeError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| WorktreeError(&args[0], &args[1], cause)),
);
pub enum Tag_WorktreeError {}
impl ClassTag for Tag_WorktreeError { fn constructor() -> &'static NativeErrorConstructor { &C_WorktreeError } }
pub type T_WorktreeError<'a> = ClassInstance<'a, Tag_WorktreeError>;
pub fn WorktreeError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_WorktreeError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("WorktreeError"))),
        ],
    )
}
