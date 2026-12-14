#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CliPathContext {
    #[serde(rename = "product", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_product: WireText,
    #[serde(rename = "program", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_program: WireText,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
    #[serde(rename = "scripts", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scripts: MaybeMissing<bool>,
});
