#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_LandlockLauncherError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/webworker-runtime/src/shell/process/landlock.ts", "LandlockLauncherError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LandlockLauncherError(args.first(), cause)),
);
pub enum Tag_LandlockLauncherError {}
impl ClassTag for Tag_LandlockLauncherError { fn constructor() -> &'static NativeErrorConstructor { &C_LandlockLauncherError } }
pub type T_LandlockLauncherError<'a> = ClassInstance<'a, Tag_LandlockLauncherError>;
pub fn LandlockLauncherError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LandlockLauncherError, message, cause, [
    ])
}
