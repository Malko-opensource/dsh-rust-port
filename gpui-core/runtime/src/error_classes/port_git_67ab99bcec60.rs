#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_GitOutputTooLarge: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/git.ts", "GitOutputTooLarge", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| GitOutputTooLarge(args.first(), cause)),
);
pub enum Tag_GitOutputTooLarge {}
impl ClassTag for Tag_GitOutputTooLarge { fn constructor() -> &'static NativeErrorConstructor { &C_GitOutputTooLarge } }
pub type T_GitOutputTooLarge<'a> = ClassInstance<'a, Tag_GitOutputTooLarge>;
pub fn GitOutputTooLarge(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_GitOutputTooLarge, message, cause, [
        ("name", Some(WireText::from("GitOutputTooLarge"))),
    ])
}
