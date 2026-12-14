#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "binDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_binDir: MaybeMissing<WireText>,
    #[serde(rename = "skillsDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_skillsDir: MaybeMissing<WireText>,
    #[serde(rename = "releaseUrls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_releaseUrls: Vec<WireText>,
    #[serde(rename = "releaseTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_releaseTimeoutMs: WireNumber,
});
