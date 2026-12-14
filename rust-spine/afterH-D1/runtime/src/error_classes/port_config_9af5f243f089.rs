#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_config_9af5f243f089::T_SessionReferenceErrorCode as SessionReferenceErrorCode;
pub static C_SessionReferenceError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/context/session-reference/src/config.ts", "SessionReferenceError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| SessionReferenceError(&args[0], &args[1], cause)),
);
pub enum Tag_SessionReferenceError {}
impl ClassTag for Tag_SessionReferenceError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionReferenceError } }
pub type T_SessionReferenceError<'a> = ClassInstance<'a, Tag_SessionReferenceError>;
pub fn SessionReferenceError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SessionReferenceError, false,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SessionReferenceError"))),
        ],
    )
}
