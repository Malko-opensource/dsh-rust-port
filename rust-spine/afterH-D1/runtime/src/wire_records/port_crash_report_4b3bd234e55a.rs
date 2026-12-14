#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CrashReportSource, V0 => "host", V1 => "web-boot", V2 => "renderer", V3 => "main");
crate::wire_choices!(T_CrashReportPhase, V0 => "startup", V1 => "running");
crate::named_wire_record!(T_CrashReportApp {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: WireText,
    #[serde(rename = "arch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arch: WireText,
    #[serde(rename = "electron", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_electron: WireText,
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "locale", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locale: WireText,
});
