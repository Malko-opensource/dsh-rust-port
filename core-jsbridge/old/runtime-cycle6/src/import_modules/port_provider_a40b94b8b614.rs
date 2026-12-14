//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_PROVIDER_ID as C_DEEPSEEK_PROVIDER_ID;
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_DEFAULT_BASE_URL as C_DEEPSEEK_DEFAULT_BASE_URL;
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_DEFAULT_MODEL as C_DEEPSEEK_DEFAULT_MODEL;
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_DEFAULT_API_VERSION as C_DEEPSEEK_DEFAULT_API_VERSION;
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_DEFAULT_MAX_TOKENS as C_DEEPSEEK_DEFAULT_MAX_TOKENS;
pub use crate::scalar_functions::port_provider_a40b94b8b614::C_DEEPSEEK_DEFAULT_MAX_USES as C_DEEPSEEK_DEFAULT_MAX_USES;
pub use crate::wire_records::port_provider_a40b94b8b614::T_DeepSeekSearchLlmRequest as T_DeepSeekSearchLlmRequest;
pub(crate) mod imports {
    pub use crate::error_classes::port_types_d7466113a74f::C_WebError as C_WebError;
    pub use crate::error_classes::port_types_d7466113a74f::WebError as f_WebError;
}
pub(crate) fn f_accountSignedOutError(p_cause: crate::error_classes::NativeCause) -> crate::error_classes::NativeError {
    imports::f_WebError(&crate::wire::WireText([[84, 104, 101, 32, 68, 101, 101, 112, 83, 101, 101, 107, 32, 97, 99, 99, 111, 117, 110, 116, 32, 115, 105, 103, 110, 101, 100, 32, 111, 117, 116, 32, 98, 101, 102, 111, 114, 101, 32, 116, 104, 105, 115, 32, 119, 101, 98, 32, 115, 101, 97, 114, 99, 104, 32, 102, 105, 110, 105, 115, 104, 101, 100, 46, 32, 71, 117, 105, 100, 101, 32, 116, 104, 101, 32, 117, 115, 101, 114, 32, 116, 111, 32, 115, 105, 103, 110, 32, 105, 110, 32, 116, 111, 32, 68, 101, 101, 112, 83, 101, 101, 107, 32, 97, 103, 97, 105, 110, 59].as_slice(), [32, 116, 104, 101, 32, 115, 101, 97, 114, 99, 104, 32, 101, 110, 100, 112, 111, 105, 110, 116, 32, 100, 111, 101, 115, 32, 110, 111, 116, 32, 110, 101, 101, 100, 32, 99, 104, 97, 110, 103, 105, 110, 103, 46].as_slice()].concat()), &crate::wire::WireText(vec![87, 69, 66, 95, 80, 82, 79, 86, 73, 68, 69, 82, 95, 69, 82, 82, 79, 82]), Some(p_cause))
}
pub(crate) fn f_accountRejectedError(p_message: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_WebError(&crate::wire::WireText([p_message.0.as_slice(), [10, 10, 68, 101, 101, 112, 83, 101, 101, 107, 32, 114, 101, 106, 101, 99, 116, 101, 100, 32, 116, 104, 101, 32, 97, 99, 99, 111, 117, 110, 116, 32, 115, 105, 103, 110, 45, 105, 110, 32, 117, 115, 101, 100, 32, 102, 111, 114, 32, 116, 104, 105, 115, 32, 119, 101, 98, 32, 115, 101, 97, 114, 99, 104, 46, 32].as_slice(), [71, 117, 105, 100, 101, 32, 116, 104, 101, 32, 117, 115, 101, 114, 32, 116, 111, 32, 115, 105, 103, 110, 32, 105, 110, 32, 116, 111, 32, 68, 101, 101, 112, 83, 101, 101, 107, 32, 97, 103, 97, 105, 110, 59, 32, 116, 104, 101, 32, 115, 101, 97, 114, 99, 104, 32, 101, 110, 100, 112, 111, 105, 110, 116, 32, 100, 111, 101, 115, 32, 110, 111, 116, 32, 110, 101, 101, 100, 32, 99, 104, 97, 110, 103, 105, 110, 103, 46].as_slice()].concat()), &crate::wire::WireText(vec![87, 69, 66, 95, 80, 82, 79, 86, 73, 68, 69, 82, 95, 69, 82, 82, 79, 82]), None)
}
