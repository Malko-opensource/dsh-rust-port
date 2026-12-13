#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ResolutionRestartRequired: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/boot/app-boot/src/profile-resolution/resolver.ts", "ResolutionRestartRequired", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| ResolutionRestartRequired(&args[0])),
);
pub enum Tag_ResolutionRestartRequired {}
impl ClassTag for Tag_ResolutionRestartRequired { fn constructor() -> &'static NativeErrorConstructor { &C_ResolutionRestartRequired } }
pub type T_ResolutionRestartRequired<'a> = ClassInstance<'a, Tag_ResolutionRestartRequired>;
pub fn ResolutionRestartRequired(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_ResolutionRestartRequired, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("ResolutionRestartRequired"))),
        ],
    )
}
