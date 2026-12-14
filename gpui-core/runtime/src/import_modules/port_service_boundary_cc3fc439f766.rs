//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
    pub use crate::error_classes::port_config_d269ecbeb651::C_SessionQueryError as C_SessionQueryError;
    pub use crate::error_classes::port_config_d269ecbeb651::SessionQueryError as f_SessionQueryError;
}
pub(crate) fn f_unauthorizedTarget() -> crate::error_classes::NativeError {
    imports::f_HarnessError(&crate::wire::WireText(vec![115, 101, 115, 115, 105, 111, 110, 32, 116, 97, 114, 103, 101, 116, 32, 105, 115, 32, 111, 117, 116, 115, 105, 100, 101, 32, 116, 104, 101, 32, 99, 97, 108, 108, 101, 114, 32, 119, 111, 114, 107, 115, 112, 97, 99, 101]), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 84, 79, 79, 76, 95, 85, 78, 65, 85, 84, 72, 79, 82, 73, 90, 69, 68]), None)
}
pub(crate) fn f_genericFailure() -> crate::error_classes::NativeError {
    imports::f_HarnessError(&crate::wire::WireText(vec![115, 101, 115, 115, 105, 111, 110, 32, 113, 117, 101, 114, 121, 32, 111, 112, 101, 114, 97, 116, 105, 111, 110, 32, 102, 97, 105, 108, 101, 100]), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 84, 79, 79, 76, 95, 70, 65, 73, 76, 69, 68]), None)
}
