#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_FetchCaptureOptions {
    #[serde(rename = "maxRequestBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBodyBytes: WireNumber,
    #[serde(rename = "maxResponseBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBodyBytes: WireNumber,
    #[serde(rename = "maxChunkBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxChunkBytes: WireNumber,
});
