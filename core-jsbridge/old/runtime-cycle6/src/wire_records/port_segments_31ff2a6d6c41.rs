#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TextRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
});
crate::named_wire_record!(T_SegmentRule {
    #[serde(rename = "targetMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetMs: WireNumber,
    #[serde(rename = "maxCharacters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCharacters: WireNumber,
});
