#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TranslationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/translator/src/error.ts", "TranslationError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| TranslationError(&args[0], &args[1])),
);
pub enum Tag_TranslationError {}
impl ClassTag for Tag_TranslationError { fn constructor() -> &'static NativeErrorConstructor { &C_TranslationError } }
pub type T_TranslationError<'a> = ClassInstance<'a, Tag_TranslationError>;
pub fn TranslationError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_TranslationError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("TranslationError"))),
        ],
    )
}
