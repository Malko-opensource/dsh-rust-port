#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_image_error_6e36199817e2::T_ImageInputErrorCode as ImageInputErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const IMAGE_INPUT_ERROR_CODES: &[&str] = &["MODEL_DOES_NOT_SUPPORT_IMAGES", "IMAGE_UNSUPPORTED_FORMAT"];
pub(crate) fn init_IMAGE_INPUT_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(IMAGE_INPUT_ERROR_CODES) }
pub static C_ImageInputError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/fs/tool-fs/src/image-error.ts", "ImageInputError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| ImageInputError(&args[0], &args[1], cause)),
);
pub enum Tag_ImageInputError {}
impl ClassTag for Tag_ImageInputError { fn constructor() -> &'static NativeErrorConstructor { &C_ImageInputError } }
pub type T_ImageInputError<'a> = ClassInstance<'a, Tag_ImageInputError>;
pub fn ImageInputError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_ImageInputError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("ImageInputError"))),
        ],
    )
}
