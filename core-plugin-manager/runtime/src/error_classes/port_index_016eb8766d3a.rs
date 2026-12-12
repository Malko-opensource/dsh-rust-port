#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_016eb8766d3a::T_SessionMessageErrorCode as SessionMessageErrorCode;
pub static C_SessionMessageError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/tool-session-control/src/index.ts", "SessionMessageError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SessionMessageError(&args[0], &args[1], cause)),
);
pub enum Tag_SessionMessageError {}
impl ClassTag for Tag_SessionMessageError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionMessageError } }
pub type T_SessionMessageError<'a> = ClassInstance<'a, Tag_SessionMessageError>;
pub fn SessionMessageError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SessionMessageError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SessionMessageError"))),
        ],
    )
}
