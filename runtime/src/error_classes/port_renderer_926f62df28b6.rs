#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TypeGraphRenderError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/typert/generator/src/renderer.ts", "TypeGraphRenderError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| TypeGraphRenderError(args.first(), cause)),
);
pub enum Tag_TypeGraphRenderError {}
impl ClassTag for Tag_TypeGraphRenderError { fn constructor() -> &'static NativeErrorConstructor { &C_TypeGraphRenderError } }
pub type T_TypeGraphRenderError<'a> = ClassInstance<'a, Tag_TypeGraphRenderError>;
pub fn TypeGraphRenderError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_TypeGraphRenderError, message, cause, [
        ("name", Some(WireText::from("TypeGraphRenderError"))),
    ])
}
