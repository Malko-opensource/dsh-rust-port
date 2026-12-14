#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_AgentTerminalErrorCode, V0 => "user-control", V1 => "not-running", V2 => "unavailable");
crate::named_wire_record!(T_AgentTerminalRequest {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
    #[serde(rename = "policy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_policy: crate::wire_records::port_index_445cce11aec6::T_SandboxExecutionPolicy,
    #[serde(rename = "preferredShells", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preferredShells: Vec<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
});
