#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerName: WireText,
    #[serde(rename = "dshBin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshBin: MaybeMissing<WireText>,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "patches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patches: Vec<WireText>,
    #[serde(rename = "dshHome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dshHome: WireText,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "shutdownTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shutdownTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "disposeEofGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeEofGraceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "disposeGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeGraceMs: MaybeMissing<WireNumber>,
});
