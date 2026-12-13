#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_DetailFailure: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/util/plugin-detail/src/files.ts", "DetailFailure", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| DetailFailure(&args[0], &args[1], cause)),
);
pub enum Tag_DetailFailure {}
impl ClassTag for Tag_DetailFailure { fn constructor() -> &'static NativeErrorConstructor { &C_DetailFailure } }
pub type T_DetailFailure<'a> = ClassInstance<'a, Tag_DetailFailure>;
pub fn DetailFailure(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_DetailFailure, false,
        p1.clone(), p2,
        [
            ("reason", Some(p0.clone())),
            ("name", Some(WireText::from("DetailFailure"))),
        ],
    )
}
