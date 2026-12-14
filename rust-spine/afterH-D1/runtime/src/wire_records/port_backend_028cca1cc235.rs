#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StartupOptions {
    #[serde(rename = "startupSilenceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupSilenceMs: WireNumber,
    #[serde(rename = "startupTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupTimeoutMs: WireNumber,
    #[serde(rename = "probeIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_probeIntervalMs: WireNumber,
    #[serde(rename = "maxReadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReadBytes: WireNumber,
});
