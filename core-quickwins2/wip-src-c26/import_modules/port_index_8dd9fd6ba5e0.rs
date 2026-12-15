//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_8dd9fd6ba5e0::C_name as C_name;
pub(crate) mod imports {
    pub use crate::error_classes::port_mcp_806e651695ed::C_AcpMcpConfigError as C_AcpMcpConfigError;
    pub use crate::error_classes::port_mcp_806e651695ed::AcpMcpConfigError as f_AcpMcpConfigError;
    pub use crate::error_classes::port_model_control_39a71aa9576a::C_AcpModelConfigError as C_AcpModelConfigError;
    pub use crate::error_classes::port_model_control_39a71aa9576a::AcpModelConfigError as f_AcpModelConfigError;
}
