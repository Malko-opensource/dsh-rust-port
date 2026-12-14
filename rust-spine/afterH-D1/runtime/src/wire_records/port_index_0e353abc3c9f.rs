#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxInputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxInputBytes: WireNumber,
    #[serde(rename = "maxOutputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputTokens: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
    #[serde(rename = "targetWords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetWords: WireNumber,
    #[serde(rename = "targetCjkCharacters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetCjkCharacters: WireNumber,
});
