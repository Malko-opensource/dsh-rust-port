//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_index_66e1860d0000::C_DeepSeekAuthError as C_DeepSeekAuthError;
pub use crate::error_classes::port_index_66e1860d0000::DeepSeekAuthError as f_DeepSeekAuthError;
pub use crate::contracts::port_index_66e1860d0000::T_DeepSeekAuthErrorCode as T_DeepSeekAuthErrorCode;
pub use crate::error_classes::port_index_66e1860d0000::T_DeepSeekAuthError as T_DeepSeekAuthError;
pub use crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthKind as T_DeepSeekAuthKind;
pub use crate::contracts::port_types_fa781a09cfa5::T_DeepSeekAuthBilling as T_DeepSeekAuthBilling;
pub use crate::contracts::port_types_fa781a09cfa5::T_DeepSeekApiKeyHeader as T_DeepSeekApiKeyHeader;
pub use crate::wire_records::port_types_fa781a09cfa5::T_DeepSeekAuthConnection as T_DeepSeekAuthConnection;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
