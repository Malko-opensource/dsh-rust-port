#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "search", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_search: MaybeMissing<bool>,
    #[serde(rename = "fetch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetch: MaybeMissing<bool>,
    #[serde(rename = "searchMaxResults", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_searchMaxResults: MaybeMissing<WireNumber>,
    #[serde(rename = "searchMaxQueries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_searchMaxQueries: MaybeMissing<WireNumber>,
    #[serde(rename = "searchSummaryMaxChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_searchSummaryMaxChars: MaybeMissing<WireNumber>,
    #[serde(rename = "fetchTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetchTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "searchTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_searchTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "fetchMaxOutputChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetchMaxOutputChars: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_search_db37f924b981::T_WebSearchMeta as T_WebSearchMeta;
pub use crate::wire_records::port_fetch_2941b76dee3f::T_WebFetchMeta as T_WebFetchMeta;
