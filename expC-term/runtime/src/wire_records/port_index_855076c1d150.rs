#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxResults", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResults: MaybeMissing<WireNumber>,
    #[serde(rename = "maxEntries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxEntries: MaybeMissing<WireNumber>,
    #[serde(rename = "excludedDirectories", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_excludedDirectories: MaybeMissing<Vec<WireText>>,
});
pub use crate::wire_records::port_search_1d5789e4749e::T_FileSearchConfig as T_FileSearchConfig;
