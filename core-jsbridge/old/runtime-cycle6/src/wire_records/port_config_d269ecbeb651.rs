#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "readWindowMax", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readWindowMax: MaybeMissing<WireNumber>,
    #[serde(rename = "persistedReadConcurrency", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_persistedReadConcurrency: MaybeMissing<WireNumber>,
    #[serde(rename = "preparedSessionCacheSize", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_preparedSessionCacheSize: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_SessionQueryErrorCode, V0 => "SESSION_QUERY_ABORTED", V1 => "SESSION_QUERY_CORRUPT_SESSION", V2 => "SESSION_QUERY_EVENT_NOT_FOUND", V3 => "SESSION_QUERY_INDEX_FAILED", V4 => "SESSION_QUERY_INVALID_CONFIG", V5 => "SESSION_QUERY_INVALID_CURSOR", V6 => "SESSION_QUERY_INVALID_FILTER", V7 => "SESSION_QUERY_INVALID_LIMIT", V8 => "SESSION_QUERY_INVALID_QUERY", V9 => "SESSION_QUERY_INVALID_LINEAGE", V10 => "SESSION_QUERY_INVALID_SURFACE", V11 => "SESSION_QUERY_INVALID_WINDOW", V12 => "SESSION_QUERY_PERSISTENCE_FAILED", V13 => "SESSION_QUERY_SEARCH_DISABLED", V14 => "SESSION_QUERY_SESSION_NOT_FOUND", V15 => "SESSION_QUERY_STALE_CURSOR", V16 => "SESSION_QUERY_SOURCE_CONFLICT");
