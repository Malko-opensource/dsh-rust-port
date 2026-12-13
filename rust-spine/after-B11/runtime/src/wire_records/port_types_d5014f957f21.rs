#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_30_N_22_T_DingtalkAccountState_V0_f_state, V0 => "unchecked", V1 => "not-installed", V2 => "signed-out", V3 => "unverified");
crate::named_wire_record!(N_22_T_DingtalkAccountState_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_30_N_22_T_DingtalkAccountState_V0_f_state,
});
crate::wire_choices!(N_30_N_22_T_DingtalkAccountState_V1_f_state, V0 => "connected");
crate::named_wire_record!(N_22_T_DingtalkAccountState_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_30_N_22_T_DingtalkAccountState_V1_f_state,
    #[serde(rename = "userName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_userName: MaybeMissing<WireText>,
    #[serde(rename = "corpName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_corpName: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_DingtalkAccountState, "state",
    V0(N_22_T_DingtalkAccountState_V0) => ["unchecked", "not-installed", "signed-out", "unverified"],
    V1(N_22_T_DingtalkAccountState_V1) => ["connected"],
);
impl T_DingtalkAccountState {
    pub fn from_connected(f_userName: MaybeMissing<WireText>, f_corpName: MaybeMissing<WireText>) -> Self { Self::V1(N_22_T_DingtalkAccountState_V1 { f_state: N_30_N_22_T_DingtalkAccountState_V1_f_state::V0, f_userName, f_corpName }) }
}
crate::wire_choices!(T_DingtalkOperationKind, V0 => "check", V1 => "sign-in", V2 => "sign-out");
crate::wire_choices!(T_DingtalkPhase, V0 => "downloading", V1 => "authorizing", V2 => "signing-out");
crate::wire_choices!(T_DingtalkCommand, V0 => "auth-status", V1 => "auth-login", V2 => "auth-logout");
