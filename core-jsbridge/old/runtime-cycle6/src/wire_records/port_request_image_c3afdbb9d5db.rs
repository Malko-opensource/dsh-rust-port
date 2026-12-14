#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RequestImageResizePolicy {
    #[serde(rename = "minShrinkFactor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minShrinkFactor: WireNumber,
    #[serde(rename = "byteHeadroom", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_byteHeadroom: WireNumber,
});
