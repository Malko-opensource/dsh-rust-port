#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImageWireLocation {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireNumber,
    #[serde(rename = "image", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_image: WireNumber,
});
