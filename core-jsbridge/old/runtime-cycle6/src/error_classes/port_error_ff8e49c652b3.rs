#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_ff8e49c652b3::T_ShellEnvErrorCode as ShellEnvErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const SHELL_ENV_ERROR_CODES: &[&str] = &["SHELL_ENV_CONTRIBUTION_INVALID"];
pub(crate) fn init_SHELL_ENV_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(SHELL_ENV_ERROR_CODES) }
pub static C_ShellEnvError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/shell/shell-env/src/error.ts", "ShellEnvError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 2).then(|| ShellEnvError(&args[0], &args[1])),
);
pub enum Tag_ShellEnvError {}
impl ClassTag for Tag_ShellEnvError { fn constructor() -> &'static NativeErrorConstructor { &C_ShellEnvError } }
pub type T_ShellEnvError<'a> = ClassInstance<'a, Tag_ShellEnvError>;
pub fn ShellEnvError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_ShellEnvError, true,
        p0.clone(), None,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("ShellEnvError"))),
        ],
    )
}
