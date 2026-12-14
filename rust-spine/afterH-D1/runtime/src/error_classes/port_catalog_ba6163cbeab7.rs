#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_PiAiCatalogError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/llm/llm-pi-ai/src/catalog.ts", "PiAiCatalogError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| PiAiCatalogError(args.first(), cause)),
);
pub enum Tag_PiAiCatalogError {}
impl ClassTag for Tag_PiAiCatalogError { fn constructor() -> &'static NativeErrorConstructor { &C_PiAiCatalogError } }
pub type T_PiAiCatalogError<'a> = ClassInstance<'a, Tag_PiAiCatalogError>;
pub fn PiAiCatalogError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_PiAiCatalogError, message, cause, [
    ])
}
