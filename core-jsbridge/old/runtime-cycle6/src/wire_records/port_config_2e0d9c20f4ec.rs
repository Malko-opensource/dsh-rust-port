#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "backendType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_backendType: WireText,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
    #[serde(rename = "preferredShells", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preferredShells: Vec<WireText>,
    #[serde(rename = "environment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_environment: crate::wire::WireMap<WireText>,
    #[serde(rename = "startupSilenceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupSilenceMs: WireNumber,
    #[serde(rename = "startupTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupTimeoutMs: WireNumber,
    #[serde(rename = "promptSilenceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_promptSilenceMs: WireNumber,
    #[serde(rename = "probeIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_probeIntervalMs: WireNumber,
    #[serde(rename = "idleSilenceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleSilenceMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxReadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReadBytes: WireNumber,
    #[serde(rename = "readUserTerminals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readUserTerminals: bool,
});
