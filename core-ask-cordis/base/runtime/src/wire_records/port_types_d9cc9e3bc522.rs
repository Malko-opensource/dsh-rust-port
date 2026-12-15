#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_36_N_28_T_TencentMeetingAccountState_V0_f_state, V0 => "unchecked", V1 => "not-installed", V2 => "signed-out", V3 => "unverified");
crate::named_wire_record!(N_28_T_TencentMeetingAccountState_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_36_N_28_T_TencentMeetingAccountState_V0_f_state,
});
crate::wire_choices!(N_36_N_28_T_TencentMeetingAccountState_V1_f_state, V0 => "connected");
crate::named_wire_record!(N_28_T_TencentMeetingAccountState_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_36_N_28_T_TencentMeetingAccountState_V1_f_state,
    #[serde(rename = "userName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_userName: WireText,
});
crate::tagged_wire_union!(T_TencentMeetingAccountState, "state",
    V0(N_28_T_TencentMeetingAccountState_V0) => ["unchecked", "not-installed", "signed-out", "unverified"],
    V1(N_28_T_TencentMeetingAccountState_V1) => ["connected"],
);
impl T_TencentMeetingAccountState {
    pub fn from_connected(f_userName: WireText) -> Self { Self::V1(N_28_T_TencentMeetingAccountState_V1 { f_state: N_36_N_28_T_TencentMeetingAccountState_V1_f_state::V0, f_userName }) }
}
crate::wire_choices!(T_TencentMeetingOperationKind, V0 => "check", V1 => "sign-in", V2 => "sign-out");
crate::wire_choices!(T_TencentMeetingPhase, V0 => "downloading", V1 => "authorizing", V2 => "signing-out");
crate::wire_choices!(T_TencentMeetingCommand, V0 => "auth-status", V1 => "auth-login", V2 => "auth-logout");
