//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/experimental/browser-use-runtime/src/error.ts", "BROWSER_SESSION_ERROR_CODES", crate::error_classes::port_error_c57c1281ccb2::init_BROWSER_SESSION_ERROR_CODES);
}
pub fn C_BROWSER_SESSION_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/experimental/browser-use-runtime/src/error.ts", "BROWSER_SESSION_ERROR_CODES", crate::error_classes::port_error_c57c1281ccb2::init_BROWSER_SESSION_ERROR_CODES)
}
pub use crate::contracts::port_error_c57c1281ccb2::T_BrowserSessionErrorCode as T_BrowserSessionErrorCode;
pub use crate::error_classes::port_error_c57c1281ccb2::C_BrowserSessionError as C_BrowserSessionError;
pub use crate::error_classes::port_error_c57c1281ccb2::BrowserSessionError as f_BrowserSessionError;
pub use crate::error_classes::port_error_c57c1281ccb2::T_BrowserSessionError as T_BrowserSessionError;
