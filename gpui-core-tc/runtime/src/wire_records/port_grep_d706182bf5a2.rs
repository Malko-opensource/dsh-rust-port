#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GrepToolCaps {
    #[serde(rename = "maxMatches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMatches: WireNumber,
    #[serde(rename = "maxLineBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLineBytes: WireNumber,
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
crate::named_wire_record!(T_GrepInput {
    #[serde(rename = "pattern", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pattern: WireText,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "include", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_include: MaybeMissing<WireText>,
});
