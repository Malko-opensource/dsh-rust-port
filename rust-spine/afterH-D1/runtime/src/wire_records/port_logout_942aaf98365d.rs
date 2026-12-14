#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LogoutRetryPolicy {
    #[serde(rename = "maxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetries: WireNumber,
    #[serde(rename = "delayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delayMs: WireNumber,
    #[serde(rename = "requestTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTimeoutMs: WireNumber,
});
