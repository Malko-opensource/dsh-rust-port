#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_analyzer_3ef7e0b374fe::T_AnalysisMode as AnalysisMode;
pub static C_TypertAnalysisError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/typert/generator/src/analyzer.ts", "TypertAnalysisError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| TypertAnalysisError(args.first(), cause)),
);
pub enum Tag_TypertAnalysisError {}
impl ClassTag for Tag_TypertAnalysisError { fn constructor() -> &'static NativeErrorConstructor { &C_TypertAnalysisError } }
pub type T_TypertAnalysisError<'a> = ClassInstance<'a, Tag_TypertAnalysisError>;
pub fn TypertAnalysisError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_TypertAnalysisError, message, cause, [
        ("name", Some(WireText::from("TypertAnalysisError"))),
    ])
}
