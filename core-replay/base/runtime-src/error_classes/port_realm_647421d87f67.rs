#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_MaterializeError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/workflow/workflow-ptc/src/realm.ts", "MaterializeError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| MaterializeError(&args[0], &args[1])),
);
pub enum Tag_MaterializeError {}
impl ClassTag for Tag_MaterializeError { fn constructor() -> &'static NativeErrorConstructor { &C_MaterializeError } }
pub type T_MaterializeError<'a> = ClassInstance<'a, Tag_MaterializeError>;
pub fn MaterializeError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_MaterializeError, false,
        join_text([p0.clone(), WireText::from(": "), p1.clone()]), None,
        [
            ("path", Some(p0.clone())),
            ("reason", Some(p1.clone())),
            ("name", Some(WireText::from("MaterializeError"))),
        ],
    )
}
