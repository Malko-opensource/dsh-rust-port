//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_7112e0dfffc3::C_TerminalError as C_TerminalError;
pub use crate::error_classes::port_error_7112e0dfffc3::TerminalError as f_TerminalError;
pub use crate::contracts::port_error_7112e0dfffc3::T_TerminalErrorCode as T_TerminalErrorCode;
pub use crate::error_classes::port_error_7112e0dfffc3::T_TerminalError as T_TerminalError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
