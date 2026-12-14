#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_16_N_9_T_Omitted_V0_f_kind, V0 => "none");
crate::named_wire_record!(N_9_T_Omitted_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Omitted_V0_f_kind,
});
crate::wire_choices!(N_16_N_9_T_Omitted_V1_f_kind, V0 => "exact");
crate::named_wire_record!(N_9_T_Omitted_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Omitted_V1_f_kind,
    #[serde(rename = "count", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_count: WireNumber,
});
crate::wire_choices!(N_16_N_9_T_Omitted_V2_f_kind, V0 => "unknown");
crate::named_wire_record!(N_9_T_Omitted_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Omitted_V2_f_kind,
});
crate::tagged_wire_union!(T_Omitted, "kind",
    V0(N_9_T_Omitted_V0) => ["none"],
    V1(N_9_T_Omitted_V1) => ["exact"],
    V2(N_9_T_Omitted_V2) => ["unknown"],
);
impl T_Omitted {
    pub fn from_none() -> Self { Self::V0(N_9_T_Omitted_V0 { f_kind: N_16_N_9_T_Omitted_V0_f_kind::V0 }) }
    pub fn from_exact(f_count: WireNumber) -> Self { Self::V1(N_9_T_Omitted_V1 { f_kind: N_16_N_9_T_Omitted_V1_f_kind::V0, f_count }) }
    pub fn from_unknown() -> Self { Self::V2(N_9_T_Omitted_V2 { f_kind: N_16_N_9_T_Omitted_V2_f_kind::V0 }) }
}
crate::named_wire_record!(T_PushDecision {
    #[serde(rename = "kept", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kept: bool,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_RetainedText {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "omittedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedBytes: T_Omitted,
});
crate::wire_choices!(N_23_T_ItemRetentionStrategy_f_kind, V0 => "head");
crate::named_wire_record!(T_ItemRetentionStrategy {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_ItemRetentionStrategy_f_kind,
    #[serde(rename = "maxItems", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxItems: WireNumber,
});
crate::wire_choices!(N_31_N_23_T_TextRetentionStrategy_V0_f_kind, V0 => "head");
crate::named_wire_record!(N_23_T_TextRetentionStrategy_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_TextRetentionStrategy_V0_f_kind,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::wire_choices!(N_31_N_23_T_TextRetentionStrategy_V1_f_kind, V0 => "tail");
crate::named_wire_record!(N_23_T_TextRetentionStrategy_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_TextRetentionStrategy_V1_f_kind,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::wire_choices!(N_31_N_23_T_TextRetentionStrategy_V2_f_kind, V0 => "headTail");
crate::named_wire_record!(N_23_T_TextRetentionStrategy_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_TextRetentionStrategy_V2_f_kind,
    #[serde(rename = "headBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headBytes: WireNumber,
    #[serde(rename = "tailBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tailBytes: WireNumber,
});
crate::tagged_wire_union!(T_TextRetentionStrategy, "kind",
    V0(N_23_T_TextRetentionStrategy_V0) => ["head"],
    V1(N_23_T_TextRetentionStrategy_V1) => ["tail"],
    V2(N_23_T_TextRetentionStrategy_V2) => ["headTail"],
);
impl T_TextRetentionStrategy {
    pub fn from_head(f_maxBytes: WireNumber) -> Self { Self::V0(N_23_T_TextRetentionStrategy_V0 { f_kind: N_31_N_23_T_TextRetentionStrategy_V0_f_kind::V0, f_maxBytes }) }
    pub fn from_tail(f_maxBytes: WireNumber) -> Self { Self::V1(N_23_T_TextRetentionStrategy_V1 { f_kind: N_31_N_23_T_TextRetentionStrategy_V1_f_kind::V0, f_maxBytes }) }
    pub fn from_headTail(f_headBytes: WireNumber, f_tailBytes: WireNumber) -> Self { Self::V2(N_23_T_TextRetentionStrategy_V2 { f_kind: N_31_N_23_T_TextRetentionStrategy_V2_f_kind::V0, f_headBytes, f_tailBytes }) }
}
crate::wire_choices!(N_17_T_RetentionNotice_f_strategy, V0 => "head", V1 => "tail", V2 => "headTail");
crate::wire_choices!(N_17_T_RetentionNotice_f_unit, V0 => "items", V1 => "bytes", V2 => "chars", V3 => "lines");
crate::named_wire_record!(N_30_N_17_T_RetentionNotice_f_limit_Object {
    #[serde(rename = "head", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_head: WireNumber,
    #[serde(rename = "tail", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tail: WireNumber,
});
crate::wire_shape_union!(N_17_T_RetentionNotice_f_limit, Number(WireNumber), Object(N_30_N_17_T_RetentionNotice_f_limit_Object));
crate::named_wire_record!(T_RetentionNotice {
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: WireText,
    #[serde(rename = "strategy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_strategy: N_17_T_RetentionNotice_f_strategy,
    #[serde(rename = "unit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_unit: N_17_T_RetentionNotice_f_unit,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: N_17_T_RetentionNotice_f_limit,
    #[serde(rename = "kept", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kept: WireNumber,
    #[serde(rename = "omitted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omitted: T_Omitted,
});
