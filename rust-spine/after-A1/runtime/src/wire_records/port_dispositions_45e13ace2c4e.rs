#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReleasedV0PayloadDisposition {
    #[serde(rename = "required", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_required: Vec<WireText>,
    #[serde(rename = "optional", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_optional: Vec<WireText>,
    #[serde(rename = "opaque", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_opaque: Vec<WireText>,
});
