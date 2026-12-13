//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_876482762cf7::C_SubagentError as C_SubagentError;
pub use crate::error_classes::port_error_876482762cf7::SubagentError as f_SubagentError;
pub use crate::contracts::port_error_876482762cf7::T_SubagentErrorCode as T_SubagentErrorCode;
pub use crate::error_classes::port_error_876482762cf7::T_SubagentError as T_SubagentError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
