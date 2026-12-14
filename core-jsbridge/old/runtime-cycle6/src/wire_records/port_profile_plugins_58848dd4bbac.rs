#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ProfilePluginLocation {
    #[serde(rename = "binName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binName: WireText,
    #[serde(rename = "profileDir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profileDir: WireText,
    #[serde(rename = "installAnchor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_installAnchor: WireText,
});
crate::named_wire_record!(T_ProfilePluginDependency {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "bundle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundle: bool,
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
});
