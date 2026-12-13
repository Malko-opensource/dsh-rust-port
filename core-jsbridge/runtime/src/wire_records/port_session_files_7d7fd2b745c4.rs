#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionFixtureFile {
    #[serde(rename = "index", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_index: WireNumber,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_22_T_PersistedSessionFile_f_compression, V0 => "raw", V1 => "zstd");
crate::named_wire_record!(T_PersistedSessionFile {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "compression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compression: N_22_T_PersistedSessionFile_f_compression,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
