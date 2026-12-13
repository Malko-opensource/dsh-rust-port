#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ViewerListTiming {
    #[serde(rename = "listIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_listIntervalMs: WireNumber,
    #[serde(rename = "countIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_countIntervalMs: WireNumber,
    #[serde(rename = "maxBackoffMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBackoffMs: WireNumber,
    #[serde(rename = "pageSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pageSize: WireNumber,
});
pub type T_ViewerScope = Nullable<crate::wire_records::port_types_eae90564a431::T_ForgeReviewRepository>;
