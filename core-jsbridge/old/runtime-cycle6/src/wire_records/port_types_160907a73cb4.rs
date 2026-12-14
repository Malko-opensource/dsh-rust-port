#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DirectoryEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "hidden", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hidden: bool,
});
crate::named_wire_record!(T_DirectoryListing {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "home", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_home: WireText,
    #[serde(rename = "crumbs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_crumbs: Vec<T_DirectoryEntry>,
    #[serde(rename = "entries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entries: Vec<T_DirectoryEntry>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
