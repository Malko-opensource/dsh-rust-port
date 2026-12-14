//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_CODE_RUN_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/core/tool-registry-ptc/src/errors.ts", "CODE_RUN_ERROR_CODES", crate::error_classes::port_errors_8d26b93b3f54::init_CODE_RUN_ERROR_CODES)
}
pub use crate::error_classes::port_errors_8d26b93b3f54::C_CodeResetFailedError as C_CodeResetFailedError;
pub use crate::error_classes::port_errors_8d26b93b3f54::CodeResetFailedError as f_CodeResetFailedError;
pub use crate::contracts::port_errors_8d26b93b3f54::T_CodeRunErrorCode as T_CodeRunErrorCode;
pub use crate::error_classes::port_errors_8d26b93b3f54::T_CodeResetFailedError as T_CodeResetFailedError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
