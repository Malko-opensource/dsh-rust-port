#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "probeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_probeTimeoutMs: WireNumber,
    #[serde(rename = "iconTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_iconTimeoutMs: WireNumber,
    #[serde(rename = "launchWatchMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launchWatchMs: WireNumber,
});
