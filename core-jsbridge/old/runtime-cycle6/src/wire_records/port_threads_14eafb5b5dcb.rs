#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReviewLimits {
    #[serde(rename = "maxReviewThreads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReviewThreads: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
});
