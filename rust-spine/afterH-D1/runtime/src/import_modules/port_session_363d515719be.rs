//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_session_363d515719be::C_TAKEN_OVER as C_TAKEN_OVER;
pub use crate::scalar_declarations::port_session_363d515719be::C_POLICY_CHANGED as C_POLICY_CHANGED;
pub use crate::native_value_bodies::port_session_363d515719be::f_statusOf as f_statusOf;
pub use crate::wire_records::port_session_363d515719be::T_PanelSendOptions as T_PanelSendOptions;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_7112e0dfffc3::C_TerminalError as C_TerminalError;
    pub use crate::error_classes::port_error_7112e0dfffc3::TerminalError as f_TerminalError;
}
