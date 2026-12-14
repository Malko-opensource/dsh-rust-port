//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
pub fn f_isHarnessError(value: Option<&crate::error_classes::NativeError>) -> bool {
    value.is_some_and(|error| error.instance_of(&imports::C_HarnessError))
}
