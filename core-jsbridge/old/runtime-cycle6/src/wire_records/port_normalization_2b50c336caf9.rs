#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NormalizationPolicy {
    #[serde(rename = "maxPixels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPixels: WireNumber,
    #[serde(rename = "maxDimension", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDimension: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
