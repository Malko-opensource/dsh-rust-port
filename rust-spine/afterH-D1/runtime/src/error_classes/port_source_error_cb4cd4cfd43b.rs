#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SourceError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/schedule/schedule/src/source-error.ts", "SourceError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SourceError(&args[0], &args[1], cause)),
);
pub enum Tag_SourceError {}
impl ClassTag for Tag_SourceError { fn constructor() -> &'static NativeErrorConstructor { &C_SourceError } }
pub type T_SourceError<'a> = ClassInstance<'a, Tag_SourceError>;
pub fn SourceError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SourceError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SourceError"))),
        ],
    )
}
