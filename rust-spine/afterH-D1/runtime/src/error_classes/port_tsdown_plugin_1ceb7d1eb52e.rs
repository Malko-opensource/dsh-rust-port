#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TypertWorkerError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/typert/generator/src/tsdown-plugin.ts", "TypertWorkerError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| TypertWorkerError(args.first(), cause)),
);
pub enum Tag_TypertWorkerError {}
impl ClassTag for Tag_TypertWorkerError { fn constructor() -> &'static NativeErrorConstructor { &C_TypertWorkerError } }
pub type T_TypertWorkerError<'a> = ClassInstance<'a, Tag_TypertWorkerError>;
pub fn TypertWorkerError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_TypertWorkerError, message, cause, [
        ("name", Some(WireText::from("TypertWorkerError"))),
    ])
}
