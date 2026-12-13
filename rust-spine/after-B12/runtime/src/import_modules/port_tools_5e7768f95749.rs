//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_tools_5e7768f95749::C_McpToolRegistrationError as C_McpToolRegistrationError;
pub use crate::error_classes::port_tools_5e7768f95749::McpToolRegistrationError as f_McpToolRegistrationError;
pub use crate::error_classes::port_tools_5e7768f95749::T_McpToolRegistrationError as T_McpToolRegistrationError;
pub(crate) mod imports {
    pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpLocalError as C_McpLocalError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::McpLocalError as f_McpLocalError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpToolError as C_McpToolError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::McpToolError as f_McpToolError;
}
