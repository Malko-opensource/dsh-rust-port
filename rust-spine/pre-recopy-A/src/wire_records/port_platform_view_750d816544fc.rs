#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PlatformBounds {
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
