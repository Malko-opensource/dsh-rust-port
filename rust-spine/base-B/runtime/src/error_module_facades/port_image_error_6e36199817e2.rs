//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/fs/tool-fs/src/image-error.ts", "IMAGE_INPUT_ERROR_CODES", crate::error_classes::port_image_error_6e36199817e2::init_IMAGE_INPUT_ERROR_CODES);
}
pub fn C_IMAGE_INPUT_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/fs/tool-fs/src/image-error.ts", "IMAGE_INPUT_ERROR_CODES", crate::error_classes::port_image_error_6e36199817e2::init_IMAGE_INPUT_ERROR_CODES)
}
pub use crate::contracts::port_image_error_6e36199817e2::T_ImageInputErrorCode as T_ImageInputErrorCode;
pub use crate::error_classes::port_image_error_6e36199817e2::C_ImageInputError as C_ImageInputError;
pub use crate::error_classes::port_image_error_6e36199817e2::ImageInputError as f_ImageInputError;
pub use crate::error_classes::port_image_error_6e36199817e2::T_ImageInputError as T_ImageInputError;
