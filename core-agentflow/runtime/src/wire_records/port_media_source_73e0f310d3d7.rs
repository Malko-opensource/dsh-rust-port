#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImMediaSourcePolicy {
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: bool,
    #[serde(rename = "internal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_internal: bool,
});
