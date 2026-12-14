#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ExportSourceError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/deepseek-chat-import/src/archive.ts", "ExportSourceError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| ExportSourceError(&args[0], &args[1], cause)),
);
pub enum Tag_ExportSourceError {}
impl ClassTag for Tag_ExportSourceError { fn constructor() -> &'static NativeErrorConstructor { &C_ExportSourceError } }
pub type T_ExportSourceError<'a> = ClassInstance<'a, Tag_ExportSourceError>;
pub fn ExportSourceError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_ExportSourceError, false,
        p1.clone(), p2,
        [
            ("reason", Some(p0.clone())),
            ("name", Some(WireText::from("ExportSourceError"))),
        ],
    )
}
