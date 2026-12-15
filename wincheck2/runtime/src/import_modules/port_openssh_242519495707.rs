//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_openssh_242519495707::f_shellQuote as f_shellQuote;
pub use crate::wire_records::port_openssh_242519495707::T_SshDestination as T_SshDestination;
pub use crate::wire_records::port_openssh_242519495707::T_SshCommandResult as T_SshCommandResult;
pub use crate::wire_records::port_openssh_242519495707::T_ToolArgv as T_ToolArgv;
pub use crate::wire_records::port_openssh_242519495707::T_ScannedKey as T_ScannedKey;
pub use crate::wire_records::port_openssh_242519495707::T_RemoteDaemon as T_RemoteDaemon;
pub(crate) mod imports {
    pub use crate::error_classes::port_errors_5f8cf15fe26e::C_SshEnvironmentError as C_SshEnvironmentError;
    pub use crate::error_classes::port_errors_5f8cf15fe26e::SshEnvironmentError as f_SshEnvironmentError;
}
