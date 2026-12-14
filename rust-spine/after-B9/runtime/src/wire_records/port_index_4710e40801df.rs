#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_8_T_Config_f_pairing {
    #[serde(rename = "requestTtlMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTtlMs: WireNumber,
    #[serde(rename = "maxRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequests: WireNumber,
    #[serde(rename = "requestIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestIntervalMs: WireNumber,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
    #[serde(rename = "requestTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTimeoutMs: WireNumber,
    #[serde(rename = "maxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetries: WireNumber,
    #[serde(rename = "retryMaxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryMaxDelayMs: WireNumber,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "cookieMaxAgeDays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cookieMaxAgeDays: WireNumber,
    #[serde(rename = "ticketLifetimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ticketLifetimeMs: WireNumber,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
    #[serde(rename = "pairing", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pairing: N_8_T_Config_f_pairing,
});
