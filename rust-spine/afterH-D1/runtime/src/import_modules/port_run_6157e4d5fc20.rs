//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_OAR_FAILURE_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/experimental/subagent-oar/src/run.ts", "OAR_FAILURE_CODES", crate::error_classes::port_run_6157e4d5fc20::init_OAR_FAILURE_CODES)
}
pub use crate::error_classes::port_run_6157e4d5fc20::C_OarFailure as C_OarFailure;
pub use crate::error_classes::port_run_6157e4d5fc20::OarFailure as f_OarFailure;
pub use crate::contracts::port_run_6157e4d5fc20::T_OarFailureCode as T_OarFailureCode;
pub use crate::error_classes::port_run_6157e4d5fc20::T_OarFailure as T_OarFailure;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
