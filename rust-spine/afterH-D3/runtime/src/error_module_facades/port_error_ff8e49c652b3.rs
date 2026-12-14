//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/shell/shell-env/src/error.ts", "SHELL_ENV_ERROR_CODES", crate::error_classes::port_error_ff8e49c652b3::init_SHELL_ENV_ERROR_CODES);
}
pub fn C_SHELL_ENV_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/shell/shell-env/src/error.ts", "SHELL_ENV_ERROR_CODES", crate::error_classes::port_error_ff8e49c652b3::init_SHELL_ENV_ERROR_CODES)
}
pub use crate::contracts::port_error_ff8e49c652b3::T_ShellEnvErrorCode as T_ShellEnvErrorCode;
pub use crate::error_classes::port_error_ff8e49c652b3::C_ShellEnvError as C_ShellEnvError;
pub use crate::error_classes::port_error_ff8e49c652b3::ShellEnvError as f_ShellEnvError;
pub use crate::error_classes::port_error_ff8e49c652b3::T_ShellEnvError as T_ShellEnvError;
