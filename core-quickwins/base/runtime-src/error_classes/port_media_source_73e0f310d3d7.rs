#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_RefusedSourceError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/im/src/media-source.ts", "RefusedSourceError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| RefusedSourceError(args.first(), cause)),
);
pub enum Tag_RefusedSourceError {}
impl ClassTag for Tag_RefusedSourceError { fn constructor() -> &'static NativeErrorConstructor { &C_RefusedSourceError } }
pub type T_RefusedSourceError<'a> = ClassInstance<'a, Tag_RefusedSourceError>;
pub fn RefusedSourceError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_RefusedSourceError, message, cause, [
        ("name", Some(WireText::from("RefusedSourceError"))),
    ])
}
