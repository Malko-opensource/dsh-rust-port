#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_content_12626bb9f4d1::T_AcpContentFailureKind as AcpContentFailureKind;
pub static C_AcpContentError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/acp/acp/src/content.ts", "AcpContentError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| AcpContentError(&args[0], &args[1], cause)),
);
pub enum Tag_AcpContentError {}
impl ClassTag for Tag_AcpContentError { fn constructor() -> &'static NativeErrorConstructor { &C_AcpContentError } }
pub type T_AcpContentError<'a> = ClassInstance<'a, Tag_AcpContentError>;
pub fn AcpContentError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_AcpContentError, false,
        p0.clone(), p2,
        [
            ("kind", Some(p1.clone())),
            ("name", Some(WireText::from("AcpContentError"))),
        ],
    )
}
