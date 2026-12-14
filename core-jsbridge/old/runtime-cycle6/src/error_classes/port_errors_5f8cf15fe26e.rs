#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_errors_5f8cf15fe26e::T_SshEnvironmentErrorCode as SshEnvironmentErrorCode;
pub static C_SshEnvironmentError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/environment-ssh/src/errors.ts", "SshEnvironmentError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SshEnvironmentError(&args[0], &args[1], cause)),
);
pub enum Tag_SshEnvironmentError {}
impl ClassTag for Tag_SshEnvironmentError { fn constructor() -> &'static NativeErrorConstructor { &C_SshEnvironmentError } }
pub type T_SshEnvironmentError<'a> = ClassInstance<'a, Tag_SshEnvironmentError>;
pub fn SshEnvironmentError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SshEnvironmentError, true,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("SshEnvironmentError"))),
        ],
    )
}
