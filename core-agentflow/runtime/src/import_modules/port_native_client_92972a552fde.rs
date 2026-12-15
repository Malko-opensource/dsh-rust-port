//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_native_client_92972a552fde::C_NativeError as C_NativeError;
pub use crate::error_classes::port_native_client_92972a552fde::NativeError as f_NativeError;
pub use crate::error_classes::port_native_client_92972a552fde::T_NativeError as T_NativeError;
pub use crate::wire_records::port_native_client_92972a552fde::T_NativeClientConfig as T_NativeClientConfig;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
