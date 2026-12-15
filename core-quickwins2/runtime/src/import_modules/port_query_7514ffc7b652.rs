//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START as C_FTS_HIGHLIGHT_START;
pub use crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_END as C_FTS_HIGHLIGHT_END;
pub use crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_PORTABLE_VARIABLE_LIMIT as C_SQLITE_PORTABLE_VARIABLE_LIMIT;
pub use crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_FTS5_OUTER_PREDICATE_LIMIT as C_SQLITE_FTS5_OUTER_PREDICATE_LIMIT;
pub use crate::scalar_functions::port_query_7514ffc7b652::f_quoteFtsData as f_quoteFtsData;
pub use crate::scalar_functions::port_query_7514ffc7b652::f_sanitizeFtsText as f_sanitizeFtsText;
pub use crate::wire_records::port_query_7514ffc7b652::T_QueryLimits as T_QueryLimits;
pub use crate::wire_records::port_query_7514ffc7b652::T_SqlWhere as T_SqlWhere;
pub(crate) mod imports {
    pub use crate::error_classes::port_config_d269ecbeb651::C_SessionQueryError as C_SessionQueryError;
    pub use crate::error_classes::port_config_d269ecbeb651::SessionQueryError as f_SessionQueryError;
}
