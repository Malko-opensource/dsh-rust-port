//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_uri_7fab0270b108::C_SESSION_REFERENCE_SCHEME as C_SESSION_REFERENCE_SCHEME;
pub use crate::wire_records::port_uri_7fab0270b108::T_ParsedSessionReferenceText as T_ParsedSessionReferenceText;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_config_9af5f243f089::C_SessionReferenceError as C_SessionReferenceError;
    pub use crate::error_classes::port_config_9af5f243f089::SessionReferenceError as f_SessionReferenceError;
}
