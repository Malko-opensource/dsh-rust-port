//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_159e8c42d05f::C_name as C_name;
pub use crate::wire_records::port_index_159e8c42d05f::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_876482762cf7::C_SubagentError as C_SubagentError;
    pub use crate::error_classes::port_error_876482762cf7::SubagentError as f_SubagentError;
    pub use crate::native_predicates::port_model_selection_34b465487ef7::f_hasConfiguredLlmSelection as f_hasConfiguredLlmSelection;
    pub use crate::record_functions::port_model_selection_34b465487ef7::f_hasDelegationModelRequest as f_hasDelegationModelRequest;
}
