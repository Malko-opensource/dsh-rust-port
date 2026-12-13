#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_LensFiles = crate::wire::WireMap<crate::wire_records::port_types_eae90564a431::T_ForgeLensKeep>;
crate::named_wire_record!(T_LensLimits {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxReadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReadBytes: WireNumber,
    #[serde(rename = "maxResultBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResultBytes: WireNumber,
});
