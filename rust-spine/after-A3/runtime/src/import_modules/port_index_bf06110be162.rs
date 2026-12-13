//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_bf06110be162::C_name as C_name;
pub use crate::wire_records::port_config_8a83aada4901::T_Config as T_Config;
pub use crate::wire_records::port_config_8a83aada4901::T_Config as T_TerminalLocalConfig;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_7112e0dfffc3::C_TerminalError as C_TerminalError;
    pub use crate::error_classes::port_error_7112e0dfffc3::TerminalError as f_TerminalError;
    pub use crate::scalar_declarations::port_index_85d6c2cd071a::C_ENCODING_PREAMBLE as C_ENCODING_PREAMBLE;
    pub use crate::scalar_functions::port_sanitize_4eac7cac6ce4::C_CONTROLLED_PROMPT as C_CONTROLLED_PROMPT;
}
pub(crate) fn f_startupTimeout() -> crate::error_classes::NativeError {
    imports::f_TerminalError(&crate::wire::WireText(vec![80, 84, 89, 32, 115, 104, 101, 108, 108, 32, 100, 105, 100, 32, 110, 111, 116, 32, 114, 101, 97, 99, 104, 32, 114, 101, 97, 100, 105, 110, 101, 115, 115, 32, 98, 101, 102, 111, 114, 101, 32, 115, 116, 97, 114, 116, 117, 112, 32, 116, 105, 109, 101, 111, 117, 116]), &crate::wire::WireText(vec![83, 84, 65, 82, 84, 85, 80, 95, 84, 73, 77, 69, 79, 85, 84]), None)
}
