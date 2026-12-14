#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ToolResultPruneConfig {
    #[serde(rename = "thresholdChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thresholdChars: MaybeMissing<WireNumber>,
    #[serde(rename = "headChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headChars: MaybeMissing<WireNumber>,
    #[serde(rename = "tailChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tailChars: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ResolvedConfig {
    #[serde(rename = "thresholdChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_thresholdChars: WireNumber,
    #[serde(rename = "headChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headChars: WireNumber,
    #[serde(rename = "tailChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tailChars: WireNumber,
});
crate::named_wire_record!(T_PrunedEntry {
    #[serde(rename = "originalSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_originalSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "replacementSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replacementSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    #[serde(rename = "charsBefore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_charsBefore: WireNumber,
    #[serde(rename = "charsAfter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_charsAfter: WireNumber,
});
crate::named_wire_record!(T_PruneResult {
    #[serde(rename = "pruned", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pruned: Vec<T_PrunedEntry>,
    #[serde(rename = "charsRemoved", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_charsRemoved: WireNumber,
});
