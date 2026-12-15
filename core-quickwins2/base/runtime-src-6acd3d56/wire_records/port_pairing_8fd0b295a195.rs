#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PairingRecovery {
    #[serde(rename = "requestTtlMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTtlMs: WireNumber,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
    #[serde(rename = "requestTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTimeoutMs: WireNumber,
    #[serde(rename = "maxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetries: WireNumber,
    #[serde(rename = "retryMaxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryMaxDelayMs: WireNumber,
});
