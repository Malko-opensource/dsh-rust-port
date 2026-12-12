//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/experimental/tool-ralph/src/error.ts", "RALPH_ERROR_CODES", crate::error_classes::port_error_041b027bc4bc::init_RALPH_ERROR_CODES);
}
pub fn C_RALPH_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/experimental/tool-ralph/src/error.ts", "RALPH_ERROR_CODES", crate::error_classes::port_error_041b027bc4bc::init_RALPH_ERROR_CODES)
}
pub use crate::contracts::port_error_041b027bc4bc::T_RalphErrorCode as T_RalphErrorCode;
pub use crate::error_classes::port_error_041b027bc4bc::C_RalphError as C_RalphError;
pub use crate::error_classes::port_error_041b027bc4bc::RalphError as f_RalphError;
pub use crate::error_classes::port_error_041b027bc4bc::T_RalphError as T_RalphError;
