#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_GoalError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/goal/goal/src/runtime.ts", "GoalError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 2).then(|| GoalError(&args[0], &args[1])),
);
pub enum Tag_GoalError {}
impl ClassTag for Tag_GoalError { fn constructor() -> &'static NativeErrorConstructor { &C_GoalError } }
pub type T_GoalError<'a> = ClassInstance<'a, Tag_GoalError>;
pub fn GoalError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_GoalError, true,
        p0.clone(), None,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("GoalError"))),
        ],
    )
}
