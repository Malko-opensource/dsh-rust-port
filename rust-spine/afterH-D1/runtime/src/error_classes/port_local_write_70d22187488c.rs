#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_LocalChangesStale: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-write.ts", "LocalChangesStale", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LocalChangesStale(args.first(), cause)),
);
pub enum Tag_LocalChangesStale {}
impl ClassTag for Tag_LocalChangesStale { fn constructor() -> &'static NativeErrorConstructor { &C_LocalChangesStale } }
pub type T_LocalChangesStale<'a> = ClassInstance<'a, Tag_LocalChangesStale>;
pub fn LocalChangesStale(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LocalChangesStale, message, cause, [
        ("name", Some(WireText::from("LocalChangesStale"))),
    ])
}
pub static C_LocalPathReplaced: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-write.ts", "LocalPathReplaced", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| LocalPathReplaced(args.first(), cause)),
);
pub enum Tag_LocalPathReplaced {}
impl ClassTag for Tag_LocalPathReplaced { fn constructor() -> &'static NativeErrorConstructor { &C_LocalPathReplaced } }
pub type T_LocalPathReplaced<'a> = ClassInstance<'a, Tag_LocalPathReplaced>;
pub fn LocalPathReplaced(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_LocalPathReplaced, message, cause, [
        ("name", Some(WireText::from("LocalPathReplaced"))),
    ])
}
