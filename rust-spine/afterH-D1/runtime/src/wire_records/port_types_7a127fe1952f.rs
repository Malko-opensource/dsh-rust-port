#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SpillLocator = crate::brands::port_types_7a127fe1952f::T_SpillLocator;
crate::named_wire_record!(T_SpillOwner {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_21_N_13_T_SpillSource_V0_f_kind, V0 => "tool");
crate::named_wire_record!(N_13_T_SpillSource_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_SpillSource_V0_f_kind,
    #[serde(rename = "toolName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolName: WireText,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
crate::wire_choices!(N_21_N_13_T_SpillSource_V1_f_kind, V0 => "session-reference");
crate::named_wire_record!(N_13_T_SpillSource_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_SpillSource_V1_f_kind,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
crate::tagged_wire_union!(T_SpillSource, "kind",
    V0(N_13_T_SpillSource_V0) => ["tool"],
    V1(N_13_T_SpillSource_V1) => ["session-reference"],
);
impl T_SpillSource {
    pub fn from_tool(f_toolName: WireText, f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_label: WireText) -> Self { Self::V0(N_13_T_SpillSource_V0 { f_kind: N_21_N_13_T_SpillSource_V0_f_kind::V0, f_toolName, f_callId, f_label }) }
}
crate::named_wire_record!(T_SaveTextSpill {
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: T_SpillOwner,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_SpillSource,
    #[serde(rename = "suggestedName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_suggestedName: WireText,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::named_wire_record!(T_SpillRef {
    #[serde(rename = "locator", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locator: T_SpillLocator,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "retrievalHint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retrievalHint: WireText,
});
