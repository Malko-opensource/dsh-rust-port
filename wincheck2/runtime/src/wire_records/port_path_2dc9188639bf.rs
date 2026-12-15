#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ParsedPath {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "dir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dir: WireText,
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: WireText,
    #[serde(rename = "ext", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ext: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
