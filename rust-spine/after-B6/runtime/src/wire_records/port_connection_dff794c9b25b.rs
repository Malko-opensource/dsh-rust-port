#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReconnectConfig {
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "initialDelayMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initialDelayMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxDelayMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDelayMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxAttempts", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxAttempts: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ResolvedReconnectPolicy {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
    #[serde(rename = "initialDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_initialDelayMs: WireNumber,
    #[serde(rename = "maxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDelayMs: WireNumber,
    #[serde(rename = "maxAttempts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAttempts: WireNumber,
});
