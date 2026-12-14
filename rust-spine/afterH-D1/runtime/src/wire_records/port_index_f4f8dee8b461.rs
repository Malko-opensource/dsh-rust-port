#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "secretEnv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secretEnv: WireText,
    #[serde(rename = "maxBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBodyBytes: WireNumber,
});
