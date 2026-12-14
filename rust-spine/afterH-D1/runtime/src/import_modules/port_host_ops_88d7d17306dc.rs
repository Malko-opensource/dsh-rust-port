//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_host_ops_88d7d17306dc::C_FS_MAX_BYTES as C_FS_MAX_BYTES;
pub use crate::scalar_declarations::port_host_ops_88d7d17306dc::C_STORE_MAX_BYTES as C_STORE_MAX_BYTES;
pub use crate::scalar_declarations::port_host_ops_88d7d17306dc::C_HTTP_MAX_BYTES as C_HTTP_MAX_BYTES;
pub use crate::scalar_functions::port_host_ops_88d7d17306dc::f_modToolName as f_modToolName;
pub use crate::error_classes::port_host_ops_88d7d17306dc::C_ModUnansweredError as C_ModUnansweredError;
pub use crate::error_classes::port_host_ops_88d7d17306dc::ModUnansweredError as f_ModUnansweredError;
pub use crate::error_classes::port_host_ops_88d7d17306dc::T_ModUnansweredError as T_ModUnansweredError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
    pub use crate::native_value_bodies::port_spec_f25c170baff1::f_domainTable as f_domainTable;
    pub use crate::native_value_bodies::port_values_828f9af6f54b::f_record as f_record;
}
