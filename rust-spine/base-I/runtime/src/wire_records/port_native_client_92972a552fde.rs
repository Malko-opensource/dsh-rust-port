#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NativeClientConfig {
    #[serde(rename = "helperPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helperPath: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "connectTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectTimeoutMs: WireNumber,
    #[serde(rename = "screenshotTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_screenshotTimeoutMs: WireNumber,
    #[serde(rename = "axTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_axTimeoutMs: WireNumber,
    #[serde(rename = "maxRequestBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBytes: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "textEventIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_textEventIntervalMs: WireNumber,
    #[serde(rename = "maxClickHoldMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClickHoldMs: WireNumber,
});
