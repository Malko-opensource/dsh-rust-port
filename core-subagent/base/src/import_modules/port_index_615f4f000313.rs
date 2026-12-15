//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_615f4f000313::C_name as C_name;
pub(crate) mod imports {
    pub use crate::error_classes::port_index_e76e2b0a0eaf::C_LspError as C_LspError;
    pub use crate::error_classes::port_index_e76e2b0a0eaf::LspError as f_LspError;
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
}
