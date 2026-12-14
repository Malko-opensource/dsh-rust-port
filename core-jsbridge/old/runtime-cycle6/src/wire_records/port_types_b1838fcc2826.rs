#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Agent {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(T_InboxTarget, V0 => "next-turn", V1 => "next-step");
crate::named_wire_record!(T_InboxWireState {
    #[serde(rename = "next-turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_next_turn: Vec<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "next-step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_next_step: Vec<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::wire_choices!(N_61_N_48_N_24_T_TurnBoundaryProjection_f_lastStepBoundary_present_f_kind, V0 => "start", V1 => "end");
crate::named_wire_record!(N_48_N_24_T_TurnBoundaryProjection_f_lastStepBoundary_present {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_61_N_48_N_24_T_TurnBoundaryProjection_f_lastStepBoundary_present_f_kind,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::named_wire_record!(T_TurnBoundaryProjection {
    #[serde(rename = "openTurnStartSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_openTurnStartSeq: crate::wire_records::port_types_22a48cfd3f08::T_OptionalSessionSeq,
    #[serde(rename = "lastStepStartSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastStepStartSeq: crate::wire_records::port_types_22a48cfd3f08::T_OptionalSessionSeq,
    #[serde(rename = "lastStepBoundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastStepBoundary: Nullable<N_48_N_24_T_TurnBoundaryProjection_f_lastStepBoundary_present>,
    #[serde(rename = "lastTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastTurn: WireNumber,
});
crate::named_wire_record!(T_ModelSelection {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
});
crate::named_wire_record!(T_ModelSelectionProjection {
    #[serde(rename = "lastUsed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastUsed: Nullable<T_ModelSelection>,
    #[serde(rename = "next", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_next: Nullable<T_ModelSelection>,
});
pub type T_SessionEvent_81482a2deabc = T_ModelSelection;

pub fn event_SessionEvent_81482a2deabc(payload: &T_SessionEvent_81482a2deabc) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![109, 111, 100, 101, 108, 47, 115, 101, 108, 101, 99, 116, 105, 111, 110]), payload)
}
