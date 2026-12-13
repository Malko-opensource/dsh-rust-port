#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_18_T_KvUnitDescriptor_f_layout, V0 => "single", V1 => "per-record");
crate::named_wire_record!(T_KvUnitDescriptor {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "tables", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tables: Vec<WireText>,
    #[serde(rename = "hasGlobal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasGlobal: bool,
    #[serde(rename = "layout", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_layout: MaybeMissing<N_18_T_KvUnitDescriptor_f_layout>,
    #[serde(rename = "compatibleVersions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compatibleVersions: MaybeMissing<Vec<WireNumber>>,
});
