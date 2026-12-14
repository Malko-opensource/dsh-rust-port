//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::native_predicates::port_transport_3a6fe425b508::f_isRecord as f_isRecord;
pub use crate::wire_records::port_transport_3a6fe425b508::T_DeepSeekWebGuidance as T_DeepSeekWebGuidance;
pub(crate) mod imports {
    pub use crate::error_classes::port_types_d7466113a74f::C_WebError as C_WebError;
    pub use crate::error_classes::port_types_d7466113a74f::WebError as f_WebError;
}
pub fn f_invalidResponse() -> crate::error_classes::NativeError {
    imports::f_WebError(&crate::wire::WireText(vec![68, 101, 101, 112, 83, 101, 101, 107, 32, 114, 101, 116, 117, 114, 110, 101, 100, 32, 97, 110, 32, 105, 110, 118, 97, 108, 105, 100, 32, 114, 101, 115, 112, 111, 110, 115, 101, 32, 98, 111, 100, 121]), &crate::wire::WireText(vec![87, 69, 66, 95, 80, 82, 79, 86, 73, 68, 69, 82, 95, 69, 82, 82, 79, 82]), None)
}
pub(crate) fn f_accountRejectedError(p_message: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_WebError(&crate::wire::WireText([p_message.0.as_slice(), [10, 10, 68, 101, 101, 112, 83, 101, 101, 107, 32, 114, 101, 106, 101, 99, 116, 101, 100, 32, 116, 104, 101, 32, 97, 99, 99, 111, 117, 110, 116, 32, 115, 105, 103, 110, 45, 105, 110, 32, 117, 115, 101, 100, 32, 102, 111, 114, 32, 116, 104, 105, 115, 32, 119, 101, 98, 32, 114, 101, 113, 117, 101, 115, 116, 46, 32].as_slice(), [71, 117, 105, 100, 101, 32, 116, 104, 101, 32, 117, 115, 101, 114, 32, 116, 111, 32, 115, 105, 103, 110, 32, 105, 110, 32, 116, 111, 32, 68, 101, 101, 112, 83, 101, 101, 107, 32, 97, 103, 97, 105, 110, 59, 32, 116, 104, 101, 32, 101, 110, 100, 112, 111, 105, 110, 116, 32, 100, 111, 101, 115, 32, 110, 111, 116, 32, 110, 101, 101, 100, 32, 99, 104, 97, 110, 103, 105, 110, 103, 46].as_slice()].concat()), &crate::wire::WireText(vec![87, 69, 66, 95, 80, 82, 79, 86, 73, 68, 69, 82, 95, 69, 82, 82, 79, 82]), None)
}
