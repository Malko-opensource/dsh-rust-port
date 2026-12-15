#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GlobToolCaps {
    #[serde(rename = "sampleOverCapGlobResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sampleOverCapGlobResults: bool,
    #[serde(rename = "maxResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResults: WireNumber,
    #[serde(rename = "maxMetaBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMetaBytes: WireNumber,
    #[serde(rename = "rawOutputMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawOutputMaxBytes: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "stderrMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderrMaxBytes: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
});
crate::named_wire_record!(T_GlobInput {
    #[serde(rename = "pattern", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pattern: WireText,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_GlobSample {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<WireText>,
    #[serde(rename = "shown", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shown: WireNumber,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
