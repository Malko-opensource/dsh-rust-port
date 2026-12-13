#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_DesktopHostUncleanExitError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "apps/desktop/src/host-process.ts", "DesktopHostUncleanExitError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| DesktopHostUncleanExitError(args.first(), cause)),
);
pub enum Tag_DesktopHostUncleanExitError {}
impl ClassTag for Tag_DesktopHostUncleanExitError { fn constructor() -> &'static NativeErrorConstructor { &C_DesktopHostUncleanExitError } }
pub type T_DesktopHostUncleanExitError<'a> = ClassInstance<'a, Tag_DesktopHostUncleanExitError>;
pub fn DesktopHostUncleanExitError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_DesktopHostUncleanExitError, message, cause, [
    ])
}
