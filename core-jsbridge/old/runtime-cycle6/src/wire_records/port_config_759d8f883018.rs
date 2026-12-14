#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxRequestBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBytes: WireNumber,
    #[serde(rename = "maxDurationSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDurationSeconds: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
});
crate::named_wire_record!(T_ResolvedOptions {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: crate::brands::port_types_5fc8b8260df2::T_SpeechProviderId,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxRequestBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBytes: WireNumber,
    #[serde(rename = "maxDurationSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDurationSeconds: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
});
