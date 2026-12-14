#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_FileSearchConfig {
    #[serde(rename = "maxResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResults: WireNumber,
    #[serde(rename = "maxEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntries: WireNumber,
    #[serde(rename = "excludedDirectories", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_excludedDirectories: Vec<WireText>,
});
