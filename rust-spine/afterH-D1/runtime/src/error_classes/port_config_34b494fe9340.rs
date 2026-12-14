#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TargetPressureConfigError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/compaction/compaction-basic/src/config.ts", "TargetPressureConfigError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| TargetPressureConfigError(&args[0], &args[1])),
);
pub enum Tag_TargetPressureConfigError {}
impl ClassTag for Tag_TargetPressureConfigError { fn constructor() -> &'static NativeErrorConstructor { &C_TargetPressureConfigError } }
pub type T_TargetPressureConfigError<'a> = ClassInstance<'a, Tag_TargetPressureConfigError>;
pub fn TargetPressureConfigError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_TargetPressureConfigError, false,
        p1.clone(), None,
        [
            ("targetKey", Some(p0.clone())),
        ],
    )
}
