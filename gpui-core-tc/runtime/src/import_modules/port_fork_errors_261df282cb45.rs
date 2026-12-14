//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_LIVESHARE_FORK_DENIED_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/experimental/liveshare/src/host/fork-errors.ts", "LIVESHARE_FORK_DENIED_CODES", crate::error_classes::port_fork_errors_261df282cb45::init_LIVESHARE_FORK_DENIED_CODES)
}
pub use crate::scalar_declarations::port_fork_errors_261df282cb45::C_LIVESHARE_FORK_DENIED_ERROR_NAME as C_LIVESHARE_FORK_DENIED_ERROR_NAME;
pub use crate::error_classes::port_fork_errors_261df282cb45::C_LiveshareForkDeniedError as C_LiveshareForkDeniedError;
pub use crate::error_classes::port_fork_errors_261df282cb45::LiveshareForkDeniedError as f_LiveshareForkDeniedError;
pub use crate::native_value_bodies::port_fork_errors_261df282cb45::f_outsideWorkspaceDenial as f_outsideWorkspaceDenial;
pub use crate::contracts::port_fork_errors_261df282cb45::T_LiveshareForkDeniedCode as T_LiveshareForkDeniedCode;
pub use crate::error_classes::port_fork_errors_261df282cb45::T_LiveshareForkDeniedError as T_LiveshareForkDeniedError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
