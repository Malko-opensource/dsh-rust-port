//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_names_35ed6e0b7b8f::C_ROOT_AGENT_NAME as C_ROOT_AGENT_NAME;
pub use crate::scalar_functions::port_names_35ed6e0b7b8f::f_isAgentName as f_isAgentName;
pub use crate::scalar_functions::port_names_35ed6e0b7b8f::f_parentAgentPath as f_parentAgentPath;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_876482762cf7::C_SubagentError as C_SubagentError;
    pub use crate::error_classes::port_error_876482762cf7::SubagentError as f_SubagentError;
}
