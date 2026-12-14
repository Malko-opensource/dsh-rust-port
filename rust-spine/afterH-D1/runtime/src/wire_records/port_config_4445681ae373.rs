#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionCommandAllow, V0 => "all", V1 => "admins");
crate::named_wire_record!(T_SessionCommandsConfig {
    #[serde(rename = "allow", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allow: T_SessionCommandAllow,
    #[serde(rename = "admins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_admins: Vec<WireText>,
    #[serde(rename = "passthrough", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_passthrough: Vec<WireText>,
    #[serde(rename = "resettable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resettable: Vec<WireText>,
    #[serde(rename = "locale", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locale: crate::wire_records::port_locale_1795b44ceb3d::T_SessionCommandsLocale,
    #[serde(rename = "retentionMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retentionMs: WireNumber,
});
pub type T_Config = T_SessionCommandsConfig;
