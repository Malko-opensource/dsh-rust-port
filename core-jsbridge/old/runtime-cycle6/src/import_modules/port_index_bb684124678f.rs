//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_APPLICATION_ID as C_SESSION_QUERY_SQLITE_APPLICATION_ID;
pub use crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_SCHEMA_VERSION as C_SESSION_QUERY_SQLITE_SCHEMA_VERSION;
pub use crate::scalar_declarations::port_index_bb684124678f::C_SESSION_QUERY_SQLITE_PATH_KEY as C_SESSION_QUERY_SQLITE_PATH_KEY;
pub use crate::scalar_declarations::port_index_bb684124678f::C_SESSION_QUERY_SQLITE_DEFAULT_LIMIT as C_SESSION_QUERY_SQLITE_DEFAULT_LIMIT;
pub use crate::scalar_declarations::port_index_bb684124678f::C_SESSION_QUERY_SQLITE_MAX_LIMIT as C_SESSION_QUERY_SQLITE_MAX_LIMIT;
pub use crate::scalar_declarations::port_index_bb684124678f::C_SESSION_QUERY_SQLITE_SNIPPET_CHARS as C_SESSION_QUERY_SQLITE_SNIPPET_CHARS;
pub use crate::contracts::port_schema_2e0d759ada2f::T_JournalMode as T_JournalMode;
pub use crate::contracts::port_index_bb684124678f::T_OpenAt as T_OpenAt;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_config_d269ecbeb651::C_SESSION_QUERY_DEFAULT_PERSISTED_INSPECT_CONCURRENCY as C_SESSION_QUERY_DEFAULT_PERSISTED_INSPECT_CONCURRENCY;
    pub use crate::scalar_declarations::port_config_d269ecbeb651::C_SESSION_QUERY_DEFAULT_PREPARED_SESSION_CACHE_SIZE as C_SESSION_QUERY_DEFAULT_PREPARED_SESSION_CACHE_SIZE;
    pub use crate::scalar_declarations::port_config_d269ecbeb651::C_SESSION_QUERY_READ_WINDOW_MAX as C_SESSION_QUERY_READ_WINDOW_MAX;
    pub use crate::error_classes::port_config_d269ecbeb651::C_SessionQueryError as C_SessionQueryError;
    pub use crate::error_classes::port_config_d269ecbeb651::SessionQueryError as f_SessionQueryError;
    pub use crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_END as C_FTS_HIGHLIGHT_END;
    pub use crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START as C_FTS_HIGHLIGHT_START;
    pub use crate::scalar_functions::port_query_7514ffc7b652::f_quoteFtsData as f_quoteFtsData;
    pub use crate::scalar_functions::port_query_7514ffc7b652::f_sanitizeFtsText as f_sanitizeFtsText;
}
pub(crate) fn f_invalidCursor(p_cause: crate::error_classes::NativeCause) -> crate::error_classes::NativeError {
    imports::f_SessionQueryError(&crate::wire::WireText(vec![115, 101, 115, 115, 105, 111, 110, 45, 115, 101, 97, 114, 99, 104, 32, 99, 117, 114, 115, 111, 114, 32, 105, 115, 32, 105, 110, 118, 97, 108, 105, 100]), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 73, 78, 86, 65, 76, 73, 68, 95, 67, 85, 82, 83, 79, 82]), Some(p_cause))
}
pub(crate) fn f_invalidConfig(p_detail: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_SessionQueryError(&crate::wire::WireText([[115, 101, 115, 115, 105, 111, 110, 45, 115, 101, 97, 114, 99, 104, 32, 83, 81, 76, 105, 116, 101, 32, 99, 111, 110, 102, 105, 103, 58, 32].as_slice(), p_detail.0.as_slice()].concat()), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 73, 78, 86, 65, 76, 73, 68, 95, 67, 79, 78, 70, 73, 71]), None)
}
pub(crate) fn f_indexClosed() -> crate::error_classes::NativeError {
    imports::f_SessionQueryError(&crate::wire::WireText(vec![115, 101, 115, 115, 105, 111, 110, 45, 115, 101, 97, 114, 99, 104, 32, 83, 81, 76, 105, 116, 101, 32, 105, 110, 100, 101, 120, 32, 105, 115, 32, 99, 108, 111, 115, 101, 100]), &crate::wire::WireText(vec![83, 69, 83, 83, 73, 79, 78, 95, 81, 85, 69, 82, 89, 95, 73, 78, 68, 69, 88, 95, 70, 65, 73, 76, 69, 68]), None)
}
