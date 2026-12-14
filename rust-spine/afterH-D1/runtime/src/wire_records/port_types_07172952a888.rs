#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OfficeLimits {
    #[serde(rename = "maxCachedEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCachedEntries: WireNumber,
    #[serde(rename = "maxCachedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCachedBytes: WireNumber,
    #[serde(rename = "maxPending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPending: WireNumber,
    #[serde(rename = "maxReaders", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReaders: WireNumber,
});
crate::named_wire_record!(T_ExcelLimits {
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "maxCells", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCells: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
});
