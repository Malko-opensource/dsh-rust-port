#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_config_d269ecbeb651::T_SessionQueryErrorCode as SessionQueryErrorCode;
pub static C_SessionQueryError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session-query/session-query/src/config.ts", "SessionQueryError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SessionQueryError(&args[0], &args[1], cause)),
);
pub enum Tag_SessionQueryError {}
impl ClassTag for Tag_SessionQueryError { fn constructor() -> &'static NativeErrorConstructor { &C_SessionQueryError } }
pub type T_SessionQueryError<'a> = ClassInstance<'a, Tag_SessionQueryError>;
pub fn SessionQueryError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SessionQueryError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SessionQueryError"))),
        ],
    )
}
