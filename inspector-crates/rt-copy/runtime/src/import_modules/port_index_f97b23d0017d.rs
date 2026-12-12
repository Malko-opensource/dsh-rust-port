//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_module_facades::port_error_c57c1281ccb2::C_BROWSER_SESSION_ERROR_CODES as C_BROWSER_SESSION_ERROR_CODES;
pub use crate::error_module_facades::port_error_c57c1281ccb2::C_BrowserSessionError as C_BrowserSessionError;
pub use crate::error_classes::port_error_c57c1281ccb2::BrowserSessionError as f_BrowserSessionError;
pub use crate::error_module_facades::port_error_c57c1281ccb2::T_BrowserSessionError as T_BrowserSessionError;
pub use crate::error_module_facades::port_error_c57c1281ccb2::T_BrowserSessionErrorCode as T_BrowserSessionErrorCode;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_c57c1281ccb2::C_BrowserSessionError as C_BrowserSessionError;
    pub use crate::error_classes::port_error_c57c1281ccb2::BrowserSessionError as f_BrowserSessionError;
}
