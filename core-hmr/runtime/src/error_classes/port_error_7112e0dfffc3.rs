#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_7112e0dfffc3::T_TerminalErrorCode as TerminalErrorCode;
pub static C_TerminalError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/terminal/terminal/src/error.ts", "TerminalError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| TerminalError(&args[0], &args[1], cause)),
);
pub enum Tag_TerminalError {}
impl ClassTag for Tag_TerminalError { fn constructor() -> &'static NativeErrorConstructor { &C_TerminalError } }
pub type T_TerminalError<'a> = ClassInstance<'a, Tag_TerminalError>;
pub fn TerminalError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_TerminalError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("TerminalError"))),
        ],
    )
}
