#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_27680eb3aa7c::T_PlanModeErrorCode as PlanModeErrorCode;
pub static C_PlanModeError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/plan/plan-mode/src/error.ts", "PlanModeError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PlanModeError(&args[0], &args[1], cause)),
);
pub enum Tag_PlanModeError {}
impl ClassTag for Tag_PlanModeError { fn constructor() -> &'static NativeErrorConstructor { &C_PlanModeError } }
pub type T_PlanModeError<'a> = ClassInstance<'a, Tag_PlanModeError>;
pub fn PlanModeError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PlanModeError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PlanModeError"))),
        ],
    )
}
