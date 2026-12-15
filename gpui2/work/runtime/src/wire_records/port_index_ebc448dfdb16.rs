#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ListingCandidate {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "isDirectory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isDirectory: bool,
    #[serde(rename = "isSymbolicLink", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isSymbolicLink: bool,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntries: WireNumber,
});
