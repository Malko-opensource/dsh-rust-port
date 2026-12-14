#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_LinuxScopeNotStartedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/subprocess/subprocess-local/src/linux-scope.ts", "LinuxScopeNotStartedError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LinuxScopeNotStartedError(args.first(), cause)),
);
pub enum Tag_LinuxScopeNotStartedError {}
impl ClassTag for Tag_LinuxScopeNotStartedError { fn constructor() -> &'static NativeErrorConstructor { &C_LinuxScopeNotStartedError } }
pub type T_LinuxScopeNotStartedError<'a> = ClassInstance<'a, Tag_LinuxScopeNotStartedError>;
pub fn LinuxScopeNotStartedError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LinuxScopeNotStartedError, message, cause, [
        ("name", Some(WireText::from("LinuxScopeNotStartedError"))),
    ])
}
