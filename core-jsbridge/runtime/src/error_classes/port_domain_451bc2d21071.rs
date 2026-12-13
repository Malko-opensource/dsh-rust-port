#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ScheduleLogError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/schedule/schedule/src/domain.ts", "ScheduleLogError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| ScheduleLogError(&args[0])),
);
pub enum Tag_ScheduleLogError {}
impl ClassTag for Tag_ScheduleLogError { fn constructor() -> &'static NativeErrorConstructor { &C_ScheduleLogError } }
pub type T_ScheduleLogError<'a> = ClassInstance<'a, Tag_ScheduleLogError>;
pub fn ScheduleLogError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_ScheduleLogError, false,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("corrupt_schedule_log"))),
            ("name", Some(WireText::from("ScheduleLogError"))),
        ],
    )
}
pub static C_ScheduleInputError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/schedule/schedule/src/domain.ts", "ScheduleInputError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| ScheduleInputError(&args[0], &args[1], cause)),
);
pub enum Tag_ScheduleInputError {}
impl ClassTag for Tag_ScheduleInputError { fn constructor() -> &'static NativeErrorConstructor { &C_ScheduleInputError } }
pub type T_ScheduleInputError<'a> = ClassInstance<'a, Tag_ScheduleInputError>;
pub fn ScheduleInputError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_ScheduleInputError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("ScheduleInputError"))),
        ],
    )
}
