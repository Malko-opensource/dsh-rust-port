//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_5fb6d512c566::C_TeamError as C_TeamError;
pub use crate::error_classes::port_error_5fb6d512c566::TeamError as f_TeamError;
pub use crate::error_classes::port_error_5fb6d512c566::T_TeamError as T_TeamError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
