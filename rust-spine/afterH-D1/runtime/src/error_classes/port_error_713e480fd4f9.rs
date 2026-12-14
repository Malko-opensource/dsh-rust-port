#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_713e480fd4f9::T_ImageAdmissionErrorCode as ImageAdmissionErrorCode;
pub use crate::contracts::port_error_713e480fd4f9::T_AttachmentErrorCode as AttachmentErrorCode;
pub static C_AttachmentError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/attachment/attachment/src/error.ts", "AttachmentError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| AttachmentError(&args[0], &args[1], cause)),
);
pub enum Tag_AttachmentError {}
impl ClassTag for Tag_AttachmentError { fn constructor() -> &'static NativeErrorConstructor { &C_AttachmentError } }
pub type T_AttachmentError<'a> = ClassInstance<'a, Tag_AttachmentError>;
pub fn AttachmentError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_AttachmentError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("AttachmentError"))),
        ],
    )
}
