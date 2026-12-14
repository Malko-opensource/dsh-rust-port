#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerName: WireText,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "permission", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_permission: crate::wire_records::port_run_c42408f2c180::T_PermissionPolicy,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "disposeEofGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeEofGraceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "disposeGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeGraceMs: MaybeMissing<WireNumber>,
});
