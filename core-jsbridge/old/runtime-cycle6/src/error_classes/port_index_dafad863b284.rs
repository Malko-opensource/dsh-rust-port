#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_UserQuestionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/interaction/user-questions/src/index.ts", "UserQuestionError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| UserQuestionError(&args[0], &args[1], cause)),
);
pub enum Tag_UserQuestionError {}
impl ClassTag for Tag_UserQuestionError { fn constructor() -> &'static NativeErrorConstructor { &C_UserQuestionError } }
pub type T_UserQuestionError<'a> = ClassInstance<'a, Tag_UserQuestionError>;
pub fn UserQuestionError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_UserQuestionError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("UserQuestionError"))),
        ],
    )
}
