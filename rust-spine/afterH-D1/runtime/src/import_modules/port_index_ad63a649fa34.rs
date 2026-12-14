//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_module_facades::port_error_ff8e49c652b3::C_ShellEnvError as C_ShellEnvError;
pub use crate::error_classes::port_error_ff8e49c652b3::ShellEnvError as f_ShellEnvError;
pub use crate::scalar_declarations::port_index_ad63a649fa34::C_name as C_name;
pub use crate::error_module_facades::port_error_ff8e49c652b3::T_ShellEnvError as T_ShellEnvError;
pub use crate::error_module_facades::port_error_ff8e49c652b3::T_ShellEnvErrorCode as T_ShellEnvErrorCode;
pub use crate::wire_records::port_index_ad63a649fa34::T_Config as T_Config;
pub use crate::wire_records::port_index_ad63a649fa34::T_BashEnvVariable as T_BashEnvVariable;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_ff8e49c652b3::C_ShellEnvError as C_ShellEnvError;
    pub use crate::error_classes::port_error_ff8e49c652b3::ShellEnvError as f_ShellEnvError;
}
