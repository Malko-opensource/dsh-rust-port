#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_LensFailed: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/lenses.ts", "LensFailed", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LensFailed(args.first(), cause)),
);
pub enum Tag_LensFailed {}
impl ClassTag for Tag_LensFailed { fn constructor() -> &'static NativeErrorConstructor { &C_LensFailed } }
pub type T_LensFailed<'a> = ClassInstance<'a, Tag_LensFailed>;
pub fn LensFailed(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LensFailed, message, cause, [
        ("name", Some(WireText::from("LensFailed"))),
    ])
}
pub static C_LensWithdrawn: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/lenses.ts", "LensWithdrawn", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LensWithdrawn(args.first(), cause)),
);
pub enum Tag_LensWithdrawn {}
impl ClassTag for Tag_LensWithdrawn { fn constructor() -> &'static NativeErrorConstructor { &C_LensWithdrawn } }
pub type T_LensWithdrawn<'a> = ClassInstance<'a, Tag_LensWithdrawn>;
pub fn LensWithdrawn(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LensWithdrawn, message, cause, [
        ("name", Some(WireText::from("LensWithdrawn"))),
    ])
}
