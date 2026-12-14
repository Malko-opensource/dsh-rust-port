#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_11_T_CuaConfig_f_agentPreset, Text(WireText), Bool(False));
crate::named_wire_record!(N_30_N_11_T_CuaConfig_f_allowedApps_item {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "executablePath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executablePath: MaybeMissing<WireText>,
    #[serde(rename = "iconPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_iconPath: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
});
crate::named_wire_record!(T_CuaConfig {
    #[serde(rename = "requireSystemInputApproval", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requireSystemInputApproval: bool,
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: N_11_T_CuaConfig_f_agentPreset,
    #[serde(rename = "standaloneRunCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_standaloneRunCode: crate::wire_records::port_config_3be595ded1f7::T_CuaStandaloneRunCodeConfig,
    #[serde(rename = "screenshotTarget", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_screenshotTarget: MaybeMissing<crate::wire_records::port_config_3be595ded1f7::T_CuaScreenshotTargetConfig>,
    #[serde(rename = "allowedApps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedApps: Vec<N_30_N_11_T_CuaConfig_f_allowedApps_item>,
    #[serde(rename = "helperPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_helperPath: MaybeMissing<WireText>,
    #[serde(rename = "buildTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_buildTimeoutMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "connectTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectTimeoutMs: WireNumber,
    #[serde(rename = "screenshotTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_screenshotTimeoutMs: WireNumber,
    #[serde(rename = "axTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_axTimeoutMs: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
    #[serde(rename = "maxAppMatches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAppMatches: WireNumber,
    #[serde(rename = "maxClipboardBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClipboardBytes: WireNumber,
    #[serde(rename = "pasteReadTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pasteReadTimeoutMs: WireNumber,
    #[serde(rename = "maxRequestBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBytes: WireNumber,
    #[serde(rename = "dragDurationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dragDurationMs: WireNumber,
    #[serde(rename = "maxClickHoldMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClickHoldMs: WireNumber,
    #[serde(rename = "dragSteps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dragSteps: WireNumber,
    #[serde(rename = "textEventIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_textEventIntervalMs: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "maxElements", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxElements: WireNumber,
    #[serde(rename = "maxDepth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDepth: WireNumber,
});
