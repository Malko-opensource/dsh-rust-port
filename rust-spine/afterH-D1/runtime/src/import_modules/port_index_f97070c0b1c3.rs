//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_f97070c0b1c3::C_name as C_name;
pub use crate::wire_records::port_config_759d8f883018::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_classes::port_index_66e1860d0000::C_DeepSeekAuthError as C_DeepSeekAuthError;
    pub use crate::error_classes::port_index_66e1860d0000::DeepSeekAuthError as f_DeepSeekAuthError;
    pub use crate::error_module_facades::port_failure_97ab1e46b7ab::C_SpeechTranscriptionError as C_SpeechTranscriptionError;
    pub use crate::error_classes::port_failure_97ab1e46b7ab::SpeechTranscriptionError as f_SpeechTranscriptionError;
    pub use crate::native_value_bodies::port_config_759d8f883018::f_resolveOptions as f_resolveOptions;
}
