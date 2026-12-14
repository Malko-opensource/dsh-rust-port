//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_SUBPROCESS_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/subprocess/subprocess/src/error.ts", "SUBPROCESS_ERROR_CODES", crate::error_classes::port_error_5a8eced668db::init_SUBPROCESS_ERROR_CODES)
}
pub use crate::error_classes::port_error_5a8eced668db::C_SubprocessError as C_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::SubprocessError as f_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::C_SubprocessExecutableNotFoundError as C_SubprocessExecutableNotFoundError;
pub use crate::error_classes::port_error_5a8eced668db::SubprocessExecutableNotFoundError as f_SubprocessExecutableNotFoundError;
pub use crate::contracts::port_error_5a8eced668db::T_SubprocessErrorCode as T_SubprocessErrorCode;
pub use crate::error_classes::port_error_5a8eced668db::T_SubprocessError as T_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::T_SubprocessExecutableNotFoundError as T_SubprocessExecutableNotFoundError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
