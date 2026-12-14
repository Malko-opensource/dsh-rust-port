#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ExportEntryInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "originalSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_originalSize: WireNumber,
    #[serde(rename = "compression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compression: WireNumber,
});
