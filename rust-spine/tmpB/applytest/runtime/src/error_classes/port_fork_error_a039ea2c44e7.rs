#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_fork_error_a039ea2c44e7::T_SessionForkErrorCode as SessionForkErrorCode;
pub static C_SessionForkError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/core/session/src/fork-error.ts", "SessionForkError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| SessionForkError(&args[0], &args[1])),
);
pub enum Tag_SessionForkError {}
impl ClassTag for Tag_SessionForkError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionForkError } }
pub type T_SessionForkError<'a> = ClassInstance<'a, Tag_SessionForkError>;
pub fn SessionForkError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_SessionForkError, false,
        p0.clone(), None,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SessionForkError"))),
        ],
    )
}
