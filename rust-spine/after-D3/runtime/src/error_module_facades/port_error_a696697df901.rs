//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/session/working-directory/src/error.ts", "WORKING_DIRECTORY_ERROR_CODES", crate::error_classes::port_error_a696697df901::init_WORKING_DIRECTORY_ERROR_CODES);
}
pub fn C_WORKING_DIRECTORY_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/session/working-directory/src/error.ts", "WORKING_DIRECTORY_ERROR_CODES", crate::error_classes::port_error_a696697df901::init_WORKING_DIRECTORY_ERROR_CODES)
}
pub use crate::contracts::port_error_a696697df901::T_WorkingDirectoryErrorCode as T_WorkingDirectoryErrorCode;
pub use crate::error_classes::port_error_a696697df901::C_WorkingDirectoryError as C_WorkingDirectoryError;
pub use crate::error_classes::port_error_a696697df901::WorkingDirectoryError as f_WorkingDirectoryError;
pub use crate::error_classes::port_error_a696697df901::T_WorkingDirectoryError as T_WorkingDirectoryError;
