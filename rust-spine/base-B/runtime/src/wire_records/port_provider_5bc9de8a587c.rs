#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_HttpFetchLimits {
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
    #[serde(rename = "maxBodyChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBodyChars: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxRedirects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRedirects: WireNumber,
    #[serde(rename = "userAgent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_userAgent: WireText,
});
