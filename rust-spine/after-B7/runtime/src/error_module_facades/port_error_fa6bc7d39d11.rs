//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/jobs/jobs/src/error.ts", "JOB_ERROR_CODES", crate::error_classes::port_error_fa6bc7d39d11::init_JOB_ERROR_CODES);
}
pub fn C_JOB_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/jobs/jobs/src/error.ts", "JOB_ERROR_CODES", crate::error_classes::port_error_fa6bc7d39d11::init_JOB_ERROR_CODES)
}
pub use crate::contracts::port_error_fa6bc7d39d11::T_JobErrorCode as T_JobErrorCode;
pub use crate::error_classes::port_error_fa6bc7d39d11::C_JobError as C_JobError;
pub use crate::error_classes::port_error_fa6bc7d39d11::JobError as f_JobError;
pub use crate::error_classes::port_error_fa6bc7d39d11::T_JobError as T_JobError;
