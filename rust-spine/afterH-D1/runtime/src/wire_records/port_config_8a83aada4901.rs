#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ShellDialect, V0 => "bash", V1 => "pwsh");
crate::named_wire_record!(T_Config {
    #[serde(rename = "backendType", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backendType: MaybeMissing<WireText>,
    #[serde(rename = "shellDialect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shellDialect: MaybeMissing<T_ShellDialect>,
    #[serde(rename = "shellPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shellPath: MaybeMissing<WireText>,
    #[serde(rename = "shellArgs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shellArgs: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "rows", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_rows: MaybeMissing<WireNumber>,
    #[serde(rename = "cols", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cols: MaybeMissing<WireNumber>,
    #[serde(rename = "scrollbackLines", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scrollbackLines: MaybeMissing<WireNumber>,
    #[serde(rename = "scrollbackMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scrollbackMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxReadBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxReadBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "pollIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pollIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "exactProbeAfterMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exactProbeAfterMs: MaybeMissing<WireNumber>,
    #[serde(rename = "idleSilenceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_idleSilenceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "handoffGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_handoffGraceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "promptTailGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_promptTailGraceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "disposeGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeGraceMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ResolvedConfig {
    #[serde(rename = "backendType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_backendType: WireText,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "scrollbackLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scrollbackLines: WireNumber,
    #[serde(rename = "scrollbackMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scrollbackMaxBytes: WireNumber,
    #[serde(rename = "maxReadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReadBytes: WireNumber,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
    #[serde(rename = "exactProbeAfterMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exactProbeAfterMs: WireNumber,
    #[serde(rename = "idleSilenceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleSilenceMs: WireNumber,
    #[serde(rename = "handoffGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handoffGraceMs: WireNumber,
    #[serde(rename = "promptTailGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_promptTailGraceMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "disposeGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_disposeGraceMs: WireNumber,
    #[serde(rename = "shellDialect", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shellDialect: T_ShellDialect,
    #[serde(rename = "shellPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shellPath: WireText,
    #[serde(rename = "shellArgs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shellArgs: Vec<WireText>,
});
