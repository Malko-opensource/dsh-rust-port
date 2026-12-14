#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GithubConnectionFailure {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "logPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_logPath: WireText,
    #[serde(rename = "kind", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_kind: MaybeMissing<crate::wire_records::port_types_cf1e3fe8b033::T_PluginInstallFailureKind>,
    #[serde(rename = "timedOut", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timedOut: MaybeMissing<bool>,
    #[serde(rename = "incompatible", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_incompatible: MaybeMissing<Vec<crate::wire_records::port_types_cf1e3fe8b033::T_IncompatiblePlugin>>,
    #[serde(rename = "unmet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_unmet: MaybeMissing<crate::wire_records::port_types_cf1e3fe8b033::N_15_T_PackageResult_f_unmet>,
    #[serde(rename = "argv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_argv: Vec<WireText>,
});
