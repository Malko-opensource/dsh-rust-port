//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub(crate) mod imports {
    pub use crate::error_classes::port_config_d269ecbeb651::C_SessionQueryError as C_SessionQueryError;
    pub use crate::error_classes::port_config_d269ecbeb651::SessionQueryError as f_SessionQueryError;
}
pub(crate) fn f_invalidRange(p_name: &crate::wire::WireText, p_detail: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_SessionQueryError(&crate::wire::WireText([[115, 101, 115, 115, 105, 111, 110, 32].as_slice(), p_name.0.as_slice(), [32, 114, 97, 110, 103, 101, 32].as_slice(), p_detail.0.as_slice()].concat()), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 73, 78, 86, 65, 76, 73, 68, 95, 70, 73, 76, 84, 69, 82]), None)
}
