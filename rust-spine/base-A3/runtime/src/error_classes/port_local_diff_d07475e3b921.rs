#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_DiffTooLarge: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "DiffTooLarge", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| DiffTooLarge(args.first(), cause)),
);
pub enum Tag_DiffTooLarge {}
impl ClassTag for Tag_DiffTooLarge { fn constructor() -> &'static NativeErrorConstructor { &C_DiffTooLarge } }
pub type T_DiffTooLarge<'a> = ClassInstance<'a, Tag_DiffTooLarge>;
pub fn DiffTooLarge(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_DiffTooLarge, message, cause, [
        ("name", Some(WireText::from("DiffTooLarge"))),
    ])
}
pub static C_FilterConfigError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "FilterConfigError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| FilterConfigError(args.first(), cause)),
);
pub enum Tag_FilterConfigError {}
impl ClassTag for Tag_FilterConfigError { fn constructor() -> &'static NativeErrorConstructor { &C_FilterConfigError } }
pub type T_FilterConfigError<'a> = ClassInstance<'a, Tag_FilterConfigError>;
pub fn FilterConfigError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_FilterConfigError, message, cause, [
        ("name", Some(WireText::from("FilterConfigError"))),
    ])
}
pub static C_NoForkPoint: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "NoForkPoint", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| NoForkPoint(args.first(), cause)),
);
pub enum Tag_NoForkPoint {}
impl ClassTag for Tag_NoForkPoint { fn constructor() -> &'static NativeErrorConstructor { &C_NoForkPoint } }
pub type T_NoForkPoint<'a> = ClassInstance<'a, Tag_NoForkPoint>;
pub fn NoForkPoint(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_NoForkPoint, message, cause, [
        ("name", Some(WireText::from("NoForkPoint"))),
    ])
}
pub static C_BaseMissing: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "BaseMissing", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| BaseMissing(args.first(), cause)),
);
pub enum Tag_BaseMissing {}
impl ClassTag for Tag_BaseMissing { fn constructor() -> &'static NativeErrorConstructor { &C_BaseMissing } }
pub type T_BaseMissing<'a> = ClassInstance<'a, Tag_BaseMissing>;
pub fn BaseMissing(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_BaseMissing, message, cause, [
        ("name", Some(WireText::from("BaseMissing"))),
    ])
}
pub static C_HeadMissing: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "HeadMissing", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| HeadMissing(args.first(), cause)),
);
pub enum Tag_HeadMissing {}
impl ClassTag for Tag_HeadMissing { fn constructor() -> &'static NativeErrorConstructor { &C_HeadMissing } }
pub type T_HeadMissing<'a> = ClassInstance<'a, Tag_HeadMissing>;
pub fn HeadMissing(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_HeadMissing, message, cause, [
        ("name", Some(WireText::from("HeadMissing"))),
    ])
}
pub static C_CommitsMissing: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "CommitsMissing", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| CommitsMissing(args.first(), cause)),
);
pub enum Tag_CommitsMissing {}
impl ClassTag for Tag_CommitsMissing { fn constructor() -> &'static NativeErrorConstructor { &C_CommitsMissing } }
pub type T_CommitsMissing<'a> = ClassInstance<'a, Tag_CommitsMissing>;
pub fn CommitsMissing(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_CommitsMissing, message, cause, [
        ("name", Some(WireText::from("CommitsMissing"))),
    ])
}
pub static C_CommitsNotLinear: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/client-ui-forge/src/local-diff.ts", "CommitsNotLinear", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| CommitsNotLinear(args.first(), cause)),
);
pub enum Tag_CommitsNotLinear {}
impl ClassTag for Tag_CommitsNotLinear { fn constructor() -> &'static NativeErrorConstructor { &C_CommitsNotLinear } }
pub type T_CommitsNotLinear<'a> = ClassInstance<'a, Tag_CommitsNotLinear>;
pub fn CommitsNotLinear(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_CommitsNotLinear, message, cause, [
        ("name", Some(WireText::from("CommitsNotLinear"))),
    ])
}
