//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_glob_c50b70bfec29::C_GLOB_MAX_RESULTS as C_GLOB_MAX_RESULTS;
pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_LINE_BYTES as C_GREP_MAX_LINE_BYTES;
pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_MATCHES as C_GREP_MAX_MATCHES;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_RAW_OUTPUT_MAX_BYTES as C_RAW_OUTPUT_MAX_BYTES;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_GRACE_MS as C_SEARCH_GRACE_MS;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_META_MAX_BYTES as C_SEARCH_META_MAX_BYTES;
pub use crate::scalar_declarations::port_search_core_75ab92d2b9ec::C_SEARCH_STDERR_MAX_BYTES as C_SEARCH_STDERR_MAX_BYTES;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_TIMEOUT_MS as C_SEARCH_TIMEOUT_MS;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::C_SearchError as C_SearchError;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::SearchError as f_SearchError;
pub use crate::scalar_declarations::port_index_7b4eee38d663::C_name as C_name;
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobInput as T_GlobInput;
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobSample as T_GlobSample;
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobToolCaps as T_GlobToolCaps;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepInput as T_GrepInput;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepToolCaps as T_GrepToolCaps;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::T_SearchError as T_SearchError;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_GrepMatch as T_GrepMatch;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_RipgrepRun as T_RipgrepRun;
pub use crate::contracts::port_search_core_75ab92d2b9ec::T_SearchErrorCode as T_SearchErrorCode;
pub use crate::wire_records::port_index_7b4eee38d663::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub use crate::scalar_declarations::port_glob_c50b70bfec29::C_GLOB_MAX_RESULTS as C_GLOB_MAX_RESULTS;
    pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_LINE_BYTES as C_GREP_MAX_LINE_BYTES;
    pub use crate::scalar_functions::port_grep_d706182bf5a2::C_GREP_MAX_MATCHES as C_GREP_MAX_MATCHES;
    pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_RAW_OUTPUT_MAX_BYTES as C_RAW_OUTPUT_MAX_BYTES;
    pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_GRACE_MS as C_SEARCH_GRACE_MS;
    pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_META_MAX_BYTES as C_SEARCH_META_MAX_BYTES;
    pub use crate::scalar_declarations::port_search_core_75ab92d2b9ec::C_SEARCH_STDERR_MAX_BYTES as C_SEARCH_STDERR_MAX_BYTES;
    pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_TIMEOUT_MS as C_SEARCH_TIMEOUT_MS;
}
