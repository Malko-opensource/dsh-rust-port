#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_HarnessError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/util/error/src/index.ts", "HarnessError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| HarnessError(&args[0], &args[1], cause)),
);
pub enum Tag_HarnessError {}
impl ClassTag for Tag_HarnessError { fn constructor() -> &'static NativeErrorConstructor { &C_HarnessError } }
pub type T_HarnessError<'a> = ClassInstance<'a, Tag_HarnessError>;
pub fn HarnessError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_HarnessError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("HarnessError"))),
        ],
    )
}
