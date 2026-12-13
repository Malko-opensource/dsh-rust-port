#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "compression", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compression: MaybeMissing<crate::wire_records::port_format_4d4cab4cc98a::T_JsonlCompression>,
    #[serde(rename = "listConcurrency", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_listConcurrency: MaybeMissing<WireNumber>,
    #[serde(rename = "recovery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_recovery: MaybeMissing<crate::wire_records::port_sqlite_cb06efa847cb::T_Recovery>,
    #[serde(rename = "coldAfterDays", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_coldAfterDays: MaybeMissing<WireNumber>,
});
