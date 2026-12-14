//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_5c16db0968bf::C_name as C_name;
pub use crate::wire_records::port_index_5c16db0968bf::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_runner_980ad9de10d0::C_DEFAULT_HOOK_TIMEOUT_MS as C_DEFAULT_HOOK_TIMEOUT_MS;
    pub use crate::scalar_declarations::port_events_e4aac02416c3::C_DEFAULT_STDERR_SUMMARY_MAX_CHARS as C_DEFAULT_STDERR_SUMMARY_MAX_CHARS;
    pub use crate::translated::port_errors_33f7a4336e19::C_HOOK_BLOCKED as C_HOOK_BLOCKED;
    pub use crate::translated::port_errors_33f7a4336e19::C_HOOK_DENIED as C_HOOK_DENIED;
    pub use crate::translated::port_errors_33f7a4336e19::C_HOOK_ERROR_NAME as C_HOOK_ERROR_NAME;
}
