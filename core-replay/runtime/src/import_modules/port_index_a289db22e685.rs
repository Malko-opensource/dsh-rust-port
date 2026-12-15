//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_render_4b0048377d8f::C_DEFAULT_MAX_LOCATIONS as C_DEFAULT_MAX_LOCATIONS;
pub use crate::scalar_functions::port_render_4b0048377d8f::C_DEFAULT_MAX_RESULT_CHARS as C_DEFAULT_MAX_RESULT_CHARS;
pub use crate::scalar_declarations::port_index_a289db22e685::C_name as C_name;
pub use crate::scalar_declarations::port_index_a289db22e685::C_DEFAULT_LSP_TOOL_TIMEOUT_MS as C_DEFAULT_LSP_TOOL_TIMEOUT_MS;
pub use crate::scalar_declarations::port_index_a289db22e685::C_LSP_PROMPT_TEXT as C_LSP_PROMPT_TEXT;
pub use crate::wire_records::port_index_a289db22e685::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_classes::port_index_e76e2b0a0eaf::C_LspError as C_LspError;
    pub use crate::error_classes::port_index_e76e2b0a0eaf::LspError as f_LspError;
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub use crate::scalar_functions::port_render_4b0048377d8f::C_DEFAULT_MAX_LOCATIONS as C_DEFAULT_MAX_LOCATIONS;
    pub use crate::scalar_functions::port_render_4b0048377d8f::C_DEFAULT_MAX_RESULT_CHARS as C_DEFAULT_MAX_RESULT_CHARS;
}
