#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SshHostKeyUntrustedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/environment-ssh/src/index.ts", "SshHostKeyUntrustedError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 1).then(|| SshHostKeyUntrustedError(&args[0])),
);
pub enum Tag_SshHostKeyUntrustedError {}
impl ClassTag for Tag_SshHostKeyUntrustedError { fn constructor() -> &'static NativeErrorConstructor { &C_SshHostKeyUntrustedError } }
pub type T_SshHostKeyUntrustedError<'a> = ClassInstance<'a, Tag_SshHostKeyUntrustedError>;
pub fn SshHostKeyUntrustedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_SshHostKeyUntrustedError, true,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("ENVIRONMENT_SSH_HOST_KEY_UNTRUSTED"))),
            ("name", Some(WireText::from("SshHostKeyUntrustedError"))),
        ],
    )
}
