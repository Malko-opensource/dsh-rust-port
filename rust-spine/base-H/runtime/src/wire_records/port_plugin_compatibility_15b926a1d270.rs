#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PluginCompatibility {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "runtimeVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtimeVersion: WireText,
    #[serde(rename = "requirements", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requirements: crate::wire::WireMap<WireText>,
    #[serde(rename = "exempted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exempted: bool,
});
