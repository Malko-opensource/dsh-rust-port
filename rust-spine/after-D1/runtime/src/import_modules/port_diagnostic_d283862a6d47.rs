//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_MCP_LOCAL_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/mcp/mcp-client/src/diagnostic.ts", "MCP_LOCAL_ERROR_CODES", crate::error_classes::port_diagnostic_d283862a6d47::init_MCP_LOCAL_ERROR_CODES)
}
pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpLocalError as C_McpLocalError;
pub use crate::error_classes::port_diagnostic_d283862a6d47::McpLocalError as f_McpLocalError;
pub fn C_MCP_TOOL_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/mcp/mcp-client/src/diagnostic.ts", "MCP_TOOL_ERROR_CODES", crate::error_classes::port_diagnostic_d283862a6d47::init_MCP_TOOL_ERROR_CODES)
}
pub use crate::error_classes::port_diagnostic_d283862a6d47::C_McpToolError as C_McpToolError;
pub use crate::error_classes::port_diagnostic_d283862a6d47::McpToolError as f_McpToolError;
pub use crate::contracts::port_diagnostic_d283862a6d47::T_McpLocalErrorCode as T_McpLocalErrorCode;
pub use crate::error_classes::port_diagnostic_d283862a6d47::T_McpLocalError as T_McpLocalError;
pub use crate::contracts::port_diagnostic_d283862a6d47::T_McpToolErrorCode as T_McpToolErrorCode;
pub use crate::error_classes::port_diagnostic_d283862a6d47::T_McpToolError as T_McpToolError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
