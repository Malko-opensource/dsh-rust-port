#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_JsonlGenerationSourceChangedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/session/session-persistence-jsonl/src/generation.ts", "JsonlGenerationSourceChangedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| JsonlGenerationSourceChangedError(&args[0])),
);
pub enum Tag_JsonlGenerationSourceChangedError {}
impl ClassTag for Tag_JsonlGenerationSourceChangedError { fn constructor() -> &'static NativeErrorConstructor { &C_JsonlGenerationSourceChangedError } }
pub type T_JsonlGenerationSourceChangedError<'a> = ClassInstance<'a, Tag_JsonlGenerationSourceChangedError>;
pub fn JsonlGenerationSourceChangedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_JsonlGenerationSourceChangedError, false,
        join_text([WireText::from("historical session generation changed during migration: \""), p0.clone(), WireText::from("\"")]), None,
        [
            ("path", Some(p0.clone())),
            ("name", Some(WireText::from("JsonlGenerationSourceChangedError"))),
        ],
    )
}
