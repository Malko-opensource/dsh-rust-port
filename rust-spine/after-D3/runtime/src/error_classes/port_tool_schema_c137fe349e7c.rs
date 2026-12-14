#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ToolSchemaError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/typert/generator/src/tool-schema.ts", "ToolSchemaError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| ToolSchemaError(args.first(), cause)),
);
pub enum Tag_ToolSchemaError {}
impl ClassTag for Tag_ToolSchemaError { fn constructor() -> &'static NativeErrorConstructor { &C_ToolSchemaError } }
pub type T_ToolSchemaError<'a> = ClassInstance<'a, Tag_ToolSchemaError>;
pub fn ToolSchemaError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_ToolSchemaError, message, cause, [
        ("name", Some(WireText::from("ToolSchemaError"))),
    ])
}
