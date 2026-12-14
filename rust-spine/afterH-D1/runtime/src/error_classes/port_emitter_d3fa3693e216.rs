#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TypertEmitError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/typert/generator/src/emitter.ts", "TypertEmitError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| TypertEmitError(args.first(), cause)),
);
pub enum Tag_TypertEmitError {}
impl ClassTag for Tag_TypertEmitError { fn constructor() -> &'static NativeErrorConstructor { &C_TypertEmitError } }
pub type T_TypertEmitError<'a> = ClassInstance<'a, Tag_TypertEmitError>;
pub fn TypertEmitError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_TypertEmitError, message, cause, [
        ("name", Some(WireText::from("TypertEmitError"))),
    ])
}
