//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/experimental/computer-use-cua-driver-native/src/error.ts", "CUA_DRIVER_ERROR_CODES", crate::error_classes::port_error_2d80efd39f97::init_CUA_DRIVER_ERROR_CODES);
}
pub fn C_CUA_DRIVER_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/experimental/computer-use-cua-driver-native/src/error.ts", "CUA_DRIVER_ERROR_CODES", crate::error_classes::port_error_2d80efd39f97::init_CUA_DRIVER_ERROR_CODES)
}
pub use crate::contracts::port_error_2d80efd39f97::T_CuaDriverErrorCode as T_CuaDriverErrorCode;
pub use crate::error_classes::port_error_2d80efd39f97::C_CuaDriverError as C_CuaDriverError;
pub use crate::error_classes::port_error_2d80efd39f97::CuaDriverError as f_CuaDriverError;
pub use crate::error_classes::port_error_2d80efd39f97::T_CuaDriverError as T_CuaDriverError;
