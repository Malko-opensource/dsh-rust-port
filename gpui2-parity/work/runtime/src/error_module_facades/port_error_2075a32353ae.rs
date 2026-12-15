//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/document/tool-document/src/error.ts", "OFFICE_TOOL_ERROR_CODES", crate::error_classes::port_error_2075a32353ae::init_OFFICE_TOOL_ERROR_CODES);
    realm.literal("packages/document/tool-document/src/error.ts", "OFFICE_KIT_FAILURE_CODES", crate::literal_initializers::port_error_2075a32353ae::init_OFFICE_KIT_FAILURE_CODES);
}
pub fn C_OFFICE_TOOL_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/document/tool-document/src/error.ts", "OFFICE_TOOL_ERROR_CODES", crate::error_classes::port_error_2075a32353ae::init_OFFICE_TOOL_ERROR_CODES)
}
pub use crate::contracts::port_error_2075a32353ae::T_OfficeToolErrorCode as T_OfficeToolErrorCode;
pub fn C_OFFICE_KIT_FAILURE_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/document/tool-document/src/error.ts", "OFFICE_KIT_FAILURE_CODES", crate::literal_initializers::port_error_2075a32353ae::init_OFFICE_KIT_FAILURE_CODES)
}
pub use crate::error_classes::port_error_2075a32353ae::C_OfficeToolError as C_OfficeToolError;
pub use crate::error_classes::port_error_2075a32353ae::OfficeToolError as f_OfficeToolError;
pub use crate::error_classes::port_error_2075a32353ae::T_OfficeToolError as T_OfficeToolError;
