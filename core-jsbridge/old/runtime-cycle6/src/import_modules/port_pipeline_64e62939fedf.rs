//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_batch_56bc61713d38::C_DEFAULT_MAX_PARALLEL_TOOL_CALLS as C_DEFAULT_MAX_PARALLEL_TOOL_CALLS;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
    pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_TOOL_ABORTED as C_TOOL_ABORTED;
    pub use crate::scalar_declarations::port_contracts_1ec37cc93711::C_TOOL_ABORTED_BEFORE_DISPATCH as C_TOOL_ABORTED_BEFORE_DISPATCH;
    pub use crate::error_classes::port_contracts_1ec37cc93711::C_ToolCompositionError as C_ToolCompositionError;
    pub use crate::error_classes::port_contracts_1ec37cc93711::ToolCompositionError as f_ToolCompositionError;
    pub use crate::translated::port_error_codes_04a046978a2f::C_APPROVAL_CANCELLED as C_APPROVAL_CANCELLED;
    pub use crate::translated::port_error_codes_04a046978a2f::C_APPROVAL_ERROR_NAME as C_APPROVAL_ERROR_NAME;
    pub use crate::translated::port_error_codes_04a046978a2f::C_APPROVAL_REJECTED as C_APPROVAL_REJECTED;
    pub use crate::translated::port_error_codes_04a046978a2f::C_APPROVAL_UNAVAILABLE as C_APPROVAL_UNAVAILABLE;
}
