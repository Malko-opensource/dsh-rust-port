//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_df1089a6a112::C_name as C_name;
pub use crate::wire_records::port_index_df1089a6a112::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_41013ff865e5::C_StorageError as C_StorageError;
    pub use crate::error_classes::port_error_41013ff865e5::StorageError as f_StorageError;
    pub use crate::scalar_functions::port_index_03e46ddefa05::f_storageBackendServiceKey as f_storageBackendServiceKey;
}
