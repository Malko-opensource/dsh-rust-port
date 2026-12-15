#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_T_ToolMessageSource_f_kind, V0 => "tool");
crate::named_wire_record!(T_ToolMessageSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_ToolMessageSource_f_kind,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
});
crate::wire_choices!(T_ContextForm, V0 => "instructions", V1 => "catalog", V2 => "snapshot", V3 => "notice", V4 => "relay", V5 => "recall");
crate::named_wire_record!(T_ContextSnapshotSection {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
