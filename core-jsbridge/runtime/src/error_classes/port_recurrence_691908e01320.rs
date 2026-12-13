#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_recurrence_691908e01320::T_RecurrenceRejection as RecurrenceRejection;
pub static C_RecurrenceInputError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/util/time/src/recurrence.ts", "RecurrenceInputError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| RecurrenceInputError(&args[0], &args[1], cause)),
);
pub enum Tag_RecurrenceInputError {}
impl ClassTag for Tag_RecurrenceInputError { fn constructor() -> &'static NativeErrorConstructor { &C_RecurrenceInputError } }
pub type T_RecurrenceInputError<'a> = ClassInstance<'a, Tag_RecurrenceInputError>;
pub fn RecurrenceInputError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_RecurrenceInputError, false,
        p1.clone(), p2,
        [
            ("reason", Some(p0.clone())),
        ],
    )
}
