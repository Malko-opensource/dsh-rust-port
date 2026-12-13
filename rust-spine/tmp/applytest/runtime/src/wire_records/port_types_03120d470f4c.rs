#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ActionCardFields = crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>;
pub type T_ActionCardId = crate::brands::port_types_03120d470f4c::T_ActionCardId;
crate::wire_choices!(T_ActionCardFence, V0 => "action-card");
crate::named_wire_record!(T_ActionCardProposal {
    #[serde(rename = "cardId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cardId: T_ActionCardId,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "brief", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_brief: WireText,
    #[serde(rename = "details", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_details: T_ActionCardFields,
});
crate::named_wire_record!(T_ActionCardDecision {
    #[serde(rename = "cardId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cardId: T_ActionCardId,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: WireText,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: WireText,
    #[serde(rename = "data", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_data: MaybeMissing<T_ActionCardFields>,
});
crate::named_wire_record!(T_ActionCardView {
    #[serde(rename = "proposals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_proposals: crate::wire::WireMap<T_ActionCardProposal>,
    #[serde(rename = "decisions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decisions: crate::wire::WireMap<T_ActionCardDecision>,
});
crate::wire_choices!(N_26_N_18_T_ActionCardResult_V0_f_status, V0 => "accepted");
crate::named_wire_record!(N_18_T_ActionCardResult_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_26_N_18_T_ActionCardResult_V0_f_status,
});
crate::wire_choices!(N_26_N_18_T_ActionCardResult_V1_f_status, V0 => "settled");
crate::named_wire_record!(N_18_T_ActionCardResult_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_26_N_18_T_ActionCardResult_V1_f_status,
    #[serde(rename = "decision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decision: T_ActionCardDecision,
});
crate::wire_choices!(N_26_N_18_T_ActionCardResult_V2_f_status, V0 => "refused");
crate::named_wire_record!(N_18_T_ActionCardResult_V2 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_26_N_18_T_ActionCardResult_V2_f_status,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::wire_choices!(N_26_N_18_T_ActionCardResult_V3_f_status, V0 => "unconfirmed");
crate::named_wire_record!(N_18_T_ActionCardResult_V3 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_26_N_18_T_ActionCardResult_V3_f_status,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_ActionCardResult, "status",
    V0(N_18_T_ActionCardResult_V0) => ["accepted"],
    V1(N_18_T_ActionCardResult_V1) => ["settled"],
    V2(N_18_T_ActionCardResult_V2) => ["refused"],
    V3(N_18_T_ActionCardResult_V3) => ["unconfirmed"],
);
impl T_ActionCardResult {
    pub fn from_accepted() -> Self { Self::V0(N_18_T_ActionCardResult_V0 { f_status: N_26_N_18_T_ActionCardResult_V0_f_status::V0 }) }
    pub fn from_settled(f_decision: T_ActionCardDecision) -> Self { Self::V1(N_18_T_ActionCardResult_V1 { f_status: N_26_N_18_T_ActionCardResult_V1_f_status::V0, f_decision }) }
    pub fn from_refused(f_reason: WireText) -> Self { Self::V2(N_18_T_ActionCardResult_V2 { f_status: N_26_N_18_T_ActionCardResult_V2_f_status::V0, f_reason }) }
    pub fn from_unconfirmed(f_reason: WireText) -> Self { Self::V3(N_18_T_ActionCardResult_V3 { f_status: N_26_N_18_T_ActionCardResult_V3_f_status::V0, f_reason }) }
}
pub type T_SessionEvent_44afb95ef64c = T_ActionCardDecision;

pub fn event_SessionEvent_44afb95ef64c(payload: &T_SessionEvent_44afb95ef64c) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![97, 99, 116, 105, 111, 110, 45, 99, 97, 114, 100, 115, 47, 100, 101, 99, 105, 115, 105, 111, 110]), payload)
}
