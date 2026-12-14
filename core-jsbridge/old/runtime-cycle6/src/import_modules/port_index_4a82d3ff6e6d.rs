//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_4a82d3ff6e6d::C_TASK_WAIT_TIMEOUT as C_TASK_WAIT_TIMEOUT;
pub use crate::wire_records::port_index_4a82d3ff6e6d::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_fa6bc7d39d11::C_JobError as C_JobError;
    pub use crate::error_classes::port_error_fa6bc7d39d11::JobError as f_JobError;
}
