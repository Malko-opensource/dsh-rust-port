#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_InvalidInstallSpecError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/boot/plugin-manager/src/install-spec.ts", "InvalidInstallSpecError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| InvalidInstallSpecError(&args[0], &args[1])),
);
pub enum Tag_InvalidInstallSpecError {}
impl ClassTag for Tag_InvalidInstallSpecError { fn constructor() -> &'static NativeErrorConstructor { &C_InvalidInstallSpecError } }
pub type T_InvalidInstallSpecError<'a> = ClassInstance<'a, Tag_InvalidInstallSpecError>;
pub fn InvalidInstallSpecError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_InvalidInstallSpecError, false,
        join_text([WireText::from("plugin-manager: "), p1.clone(), WireText::from(": "), p0.clone()]), None,
        [
            ("spec", Some(p0.clone())),
            ("reason", Some(p1.clone())),
            ("name", Some(WireText::from("InvalidInstallSpecError"))),
        ],
    )
}
