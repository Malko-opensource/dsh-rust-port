#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_17_T_PackageDocument_f_origin, V0 => "locale", V1 => "readme");
crate::named_wire_record!(T_PackageDocument {
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: N_17_T_PackageDocument_f_origin,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "markdown", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_markdown: WireText,
});
