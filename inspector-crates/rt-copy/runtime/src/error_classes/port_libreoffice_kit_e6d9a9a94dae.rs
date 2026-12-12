#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ConversionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/webworker-runtime/src/node/external_packages/libreoffice-kit.ts", "ConversionError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| ConversionError(&args[0], &args[1])),
);
pub enum Tag_ConversionError {}
impl ClassTag for Tag_ConversionError { fn constructor() -> &'static NativeErrorConstructor { &C_ConversionError } }
pub type T_ConversionError<'a> = ClassInstance<'a, Tag_ConversionError>;
pub fn ConversionError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_ConversionError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("ConversionError"))),
        ],
    )
}
