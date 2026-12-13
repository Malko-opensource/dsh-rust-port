#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ApprovalPolicy, V0 => "ask", V1 => "never");
crate::named_wire_record!(T_Config {
    #[serde(rename = "policy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_policy: MaybeMissing<T_ApprovalPolicy>,
});
crate::wire_choices!(N_27_T_SessionEvent_aa686056fab1_f_source, V0 => "delegation");
crate::named_wire_record!(T_SessionEvent_aa686056fab1 {
    #[serde(rename = "policy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_policy: T_ApprovalPolicy,
    #[serde(rename = "source", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_source: MaybeMissing<N_27_T_SessionEvent_aa686056fab1_f_source>,
});

pub fn event_SessionEvent_aa686056fab1(payload: &T_SessionEvent_aa686056fab1) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![97, 112, 112, 114, 111, 118, 97, 108, 47, 112, 111, 108, 105, 99, 121]), payload)
}
pub use crate::wire_records::port_types_b1ba8df0a5ea::T_ApprovalOutcome as T_ApprovalOutcome;
