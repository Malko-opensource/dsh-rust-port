//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_RAW_OUTPUT_MAX_BYTES as C_RAW_OUTPUT_MAX_BYTES;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_TIMEOUT_MS as C_SEARCH_TIMEOUT_MS;
pub use crate::scalar_declarations::port_search_core_75ab92d2b9ec::C_SEARCH_STDERR_MAX_BYTES as C_SEARCH_STDERR_MAX_BYTES;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_GRACE_MS as C_SEARCH_GRACE_MS;
pub use crate::scalar_functions::port_search_core_75ab92d2b9ec::C_SEARCH_META_MAX_BYTES as C_SEARCH_META_MAX_BYTES;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::C_SearchError as C_SearchError;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::SearchError as f_SearchError;
pub use crate::contracts::port_search_core_75ab92d2b9ec::T_SearchErrorCode as T_SearchErrorCode;
pub use crate::error_classes::port_search_core_75ab92d2b9ec::T_SearchError as T_SearchError;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_RipgrepRun as T_RipgrepRun;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_GrepMatch as T_GrepMatch;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
