#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "registryProbeEnabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registryProbeEnabled: bool,
    #[serde(rename = "registryProbeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registryProbeTimeoutMs: WireNumber,
    #[serde(rename = "registryProbeCacheTtlMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registryProbeCacheTtlMs: WireNumber,
});
