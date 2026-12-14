#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PanelSendOptions {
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
});
