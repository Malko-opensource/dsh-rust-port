#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ZstdFrameRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
});
crate::named_wire_record!(T_ZstdFrameScan {
    #[serde(rename = "frames", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frames: Vec<T_ZstdFrameRange>,
    #[serde(rename = "tornStart", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tornStart: MaybeMissing<WireNumber>,
});
