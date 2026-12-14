#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ApprovalRequestId = crate::brands::port_types_b1ba8df0a5ea::T_ApprovalRequestId;
crate::wire_choices!(T_ApprovalOutcome, V0 => "allowed-once", V1 => "rejected", V2 => "cancelled", V3 => "unavailable");
crate::named_wire_record!(T_SessionEvent_9fc717efdff6 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ApprovalRequestId,
    #[serde(rename = "toolName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolName: WireText,
    #[serde(rename = "callId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_callId: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ToolCallId>,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionEvent_9b4ecf00e0e9 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ApprovalRequestId,
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: T_ApprovalOutcome,
});

pub fn event_SessionEvent_9fc717efdff6(payload: &T_SessionEvent_9fc717efdff6) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![97, 112, 112, 114, 111, 118, 97, 108, 47, 97, 115, 107, 101, 100]), payload)
}

pub fn event_SessionEvent_9b4ecf00e0e9(payload: &T_SessionEvent_9b4ecf00e0e9) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![97, 112, 112, 114, 111, 118, 97, 108, 47, 100, 101, 99, 105, 100, 101, 100]), payload)
}
