#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_OfficeKitError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/document/office-kit/src/errors.ts", "OfficeKitError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| OfficeKitError(&args[0], &args[1], cause)),
);
pub enum Tag_OfficeKitError {}
impl ClassTag for Tag_OfficeKitError { fn constructor() -> &'static NativeErrorConstructor { &C_OfficeKitError } }
pub type T_OfficeKitError<'a> = ClassInstance<'a, Tag_OfficeKitError>;
pub fn OfficeKitError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_OfficeKitError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("OfficeKitError"))),
        ],
    )
}
