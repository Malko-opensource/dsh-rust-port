//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_connection_dff794c9b25b::C_DEFAULT_MAX_INSTRUCTION_BYTES as C_DEFAULT_MAX_INSTRUCTION_BYTES;
pub use crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig as T_ReconnectConfig;
pub use crate::wire_records::port_connection_dff794c9b25b::T_ResolvedReconnectPolicy as T_ResolvedReconnectPolicy;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpLocalError as C_McpLocalError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::McpLocalError as f_McpLocalError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpToolError as C_McpToolError;
    pub use crate::error_classes::port_diagnostic_d283862a6d47::McpToolError as f_McpToolError;
    pub use crate::error_classes::port_templates_9ad58f63b256::C_MissingTemplateValue as C_MissingTemplateValue;
    pub use crate::error_classes::port_templates_9ad58f63b256::MissingTemplateValue as f_MissingTemplateValue;
    pub use crate::error_classes::port_tools_5e7768f95749::C_McpToolRegistrationError as C_McpToolRegistrationError;
    pub use crate::error_classes::port_tools_5e7768f95749::McpToolRegistrationError as f_McpToolRegistrationError;
}
