//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_MATCHES as C_GREP_MAX_MATCHES;
pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_LINE_BYTES as C_GREP_MAX_LINE_BYTES;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepToolCaps as T_GrepToolCaps;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepInput as T_GrepInput;
pub(crate) mod imports {
    pub use crate::error_classes::port_search_core_75ab92d2b9ec::C_SearchError as C_SearchError;
    pub use crate::error_classes::port_search_core_75ab92d2b9ec::SearchError as f_SearchError;
}
