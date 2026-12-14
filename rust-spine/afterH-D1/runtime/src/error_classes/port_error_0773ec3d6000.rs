#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_0773ec3d6000::T_StagehandErrorCode as StagehandErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const STAGEHAND_ERROR_CODES: &[&str] = &["STAGEHAND_ACT_FAILED", "STAGEHAND_TAB_NOT_FOUND", "STAGEHAND_OPERATION_FAILED", "STAGEHAND_WORKER_FAILED", "STAGEHAND_CLEANUP_FAILED"];
pub(crate) fn init_STAGEHAND_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(STAGEHAND_ERROR_CODES) }
pub static C_StagehandError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/browser-use-stagehand-native/src/error.ts", "StagehandError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| StagehandError(&args[0], &args[1], cause)),
);
pub enum Tag_StagehandError {}
impl ClassTag for Tag_StagehandError { fn constructor() -> &'static NativeErrorConstructor { &C_StagehandError } }
pub type T_StagehandError<'a> = ClassInstance<'a, Tag_StagehandError>;
pub fn StagehandError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_StagehandError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("StagehandError"))),
        ],
    )
}
pub static C_StagehandDrainError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/browser-use-stagehand-native/src/error.ts", "StagehandDrainError", &super::port_error_0773ec3d6000::C_StagehandError,
    |args, cause| (args.len() == 1).then(|| StagehandDrainError(&args[0], cause)),
);
pub enum Tag_StagehandDrainError {}
impl ClassTag for Tag_StagehandDrainError { fn constructor() -> &'static NativeErrorConstructor { &C_StagehandDrainError } }
pub type T_StagehandDrainError<'a> = ClassInstance<'a, Tag_StagehandDrainError>;
pub fn StagehandDrainError(p0: &WireText, p1: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_StagehandDrainError, true,
        p0.clone(), p1,
        [
            ("code", Some(WireText::from("STAGEHAND_CLEANUP_FAILED"))),
            ("name", Some(WireText::from("StagehandDrainError"))),
        ],
    )
}
