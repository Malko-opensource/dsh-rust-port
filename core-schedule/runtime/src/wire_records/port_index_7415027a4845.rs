#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: crate::wire_records::port_types_1d894d2f058b::T_TranslationProvider,
    #[serde(rename = "googleEndpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_googleEndpoint: WireText,
    #[serde(rename = "bingEndpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bingEndpoint: WireText,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxTextChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTextChars: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
    #[serde(rename = "deepseekTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deepseekTimeoutMs: WireNumber,
    #[serde(rename = "deepseekMaxOutputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deepseekMaxOutputTokens: WireNumber,
});
