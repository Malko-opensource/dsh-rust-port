//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_220c5df3d2fb::C_name as C_name;
pub use crate::wire_records::port_config_dc15192668fb::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_classes::port_index_66e1860d0000::C_DeepSeekAuthError as C_DeepSeekAuthError;
    pub use crate::error_classes::port_index_66e1860d0000::DeepSeekAuthError as f_DeepSeekAuthError;
    pub use crate::error_module_facades::port_failure_0600449dfcd3::C_SpeechSynthesisError as C_SpeechSynthesisError;
    pub use crate::error_classes::port_failure_0600449dfcd3::SpeechSynthesisError as f_SpeechSynthesisError;
    pub use crate::native_value_bodies::port_config_dc15192668fb::f_resolveOptions as f_resolveOptions;
}
