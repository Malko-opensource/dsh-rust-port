#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_28_T_CuaStandaloneRunCodeConfig_f_runtime {
    #[serde(rename = "launch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_launch: MaybeMissing<crate::wire_records::port_launch_d09e075e3c68::T_LaunchConfig>,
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
crate::named_wire_record!(T_CuaStandaloneRunCodeConfig {
    #[serde(rename = "runtime", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtime: N_28_T_CuaStandaloneRunCodeConfig_f_runtime,
    #[serde(rename = "executor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executor: crate::wire_records::port_config_3eda1fdc3804::T_Config,
});
crate::named_wire_record!(T_CuaScreenshotTargetConfig {
    #[serde(rename = "longEdge", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_longEdge: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
