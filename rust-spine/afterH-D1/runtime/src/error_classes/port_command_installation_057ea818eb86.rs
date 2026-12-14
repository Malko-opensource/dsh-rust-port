#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_CommandInstallationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "apps/desktop/src/command-installation.ts", "CommandInstallationError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| CommandInstallationError(&args[0], &args[1])),
);
pub enum Tag_CommandInstallationError {}
impl ClassTag for Tag_CommandInstallationError { fn constructor() -> &'static NativeErrorConstructor { &C_CommandInstallationError } }
pub type T_CommandInstallationError<'a> = ClassInstance<'a, Tag_CommandInstallationError>;
pub fn CommandInstallationError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_CommandInstallationError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
        ],
    )
}
