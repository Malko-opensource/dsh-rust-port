#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ProfileCompatibility {
    #[serde(rename = "exemptions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exemptions: crate::wire::WireMap<Vec<WireText>>,
    #[serde(rename = "warnings", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_warnings: Vec<WireText>,
    #[serde(rename = "rewritable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rewritable: bool,
});
