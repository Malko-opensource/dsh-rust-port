//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_request_pricing_7b1e2792eff3::C_DEFAULT_MAX_REQUEST_FILES_BYTES as C_DEFAULT_MAX_REQUEST_FILES_BYTES;
pub use crate::scalar_declarations::port_request_pricing_7b1e2792eff3::C_DEFAULT_MAX_IMAGES_PER_REQUEST as C_DEFAULT_MAX_IMAGES_PER_REQUEST;
pub use crate::scalar_declarations::port_request_pricing_7b1e2792eff3::C_DEFAULT_LOW_DETAIL_IMAGE_PIXEL_BUDGET as C_DEFAULT_LOW_DETAIL_IMAGE_PIXEL_BUDGET;
pub use crate::scalar_declarations::port_request_pricing_7b1e2792eff3::C_DEFAULT_REQUEST_IMAGE_TARGET_BYTES as C_DEFAULT_REQUEST_IMAGE_TARGET_BYTES;
pub use crate::scalar_declarations::port_request_pricing_7b1e2792eff3::C_REQUEST_IMAGE_MAX_DIMENSION as C_REQUEST_IMAGE_MAX_DIMENSION;
pub(crate) mod imports {
    pub fn C_MAX_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_IMAGE_BYTES"].clone()
    }
}
