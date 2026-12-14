#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_8_T_Config_f_executionMode, V0 => "per-call", V1 => "persistent-in-memory", V2 => "vm-script");
crate::named_wire_record!(T_Config {
    #[serde(rename = "launch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_launch: MaybeMissing<crate::wire_records::port_launch_d09e075e3c68::T_LaunchConfig>,
    #[serde(rename = "executionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionMode: MaybeMissing<N_8_T_Config_f_executionMode>,
    #[serde(rename = "scriptPersistence", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scriptPersistence: MaybeMissing<bool>,
    #[serde(rename = "replScoped", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_replScoped: MaybeMissing<bool>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOutputBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOutputBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOldGenerationSizeMb", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOldGenerationSizeMb: MaybeMissing<WireNumber>,
    #[serde(rename = "maxMessageBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxMessageBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxPendingCalls", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxPendingCalls: MaybeMissing<WireNumber>,
    #[serde(rename = "stopGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopGraceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "graceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_graceMs: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_16_T_ResolvedConfig_f_executionMode, V0 => "per-call", V1 => "persistent-in-memory", V2 => "vm-script");
crate::named_wire_record!(T_ResolvedConfig {
    #[serde(rename = "launch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launch: crate::wire_records::port_launch_d09e075e3c68::T_LaunchConfig,
    #[serde(rename = "executionMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executionMode: N_16_T_ResolvedConfig_f_executionMode,
    #[serde(rename = "scriptPersistence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scriptPersistence: bool,
    #[serde(rename = "replScoped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replScoped: bool,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTimeoutMs: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxOldGenerationSizeMb", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOldGenerationSizeMb: WireNumber,
    #[serde(rename = "maxMessageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMessageBytes: WireNumber,
    #[serde(rename = "maxPendingCalls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPendingCalls: WireNumber,
    #[serde(rename = "stopGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopGraceMs: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
});
