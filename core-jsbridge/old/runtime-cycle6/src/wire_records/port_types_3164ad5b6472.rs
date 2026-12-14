#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_FeishuAppId = crate::brands::port_types_3164ad5b6472::T_FeishuAppId;
crate::wire_choices!(N_28_N_20_T_FeishuAccountState_V0_f_state, V0 => "unchecked", V1 => "not-installed", V2 => "unconfigured");
crate::named_wire_record!(N_20_T_FeishuAccountState_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_FeishuAccountState_V0_f_state,
});
crate::wire_choices!(N_28_N_20_T_FeishuAccountState_V1_f_state, V0 => "signed-out", V1 => "unverified");
crate::named_wire_record!(N_20_T_FeishuAccountState_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_FeishuAccountState_V1_f_state,
    #[serde(rename = "appId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_appId: T_FeishuAppId,
});
crate::wire_choices!(N_28_N_20_T_FeishuAccountState_V2_f_state, V0 => "connected");
crate::named_wire_record!(N_20_T_FeishuAccountState_V2 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_FeishuAccountState_V2_f_state,
    #[serde(rename = "appId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_appId: T_FeishuAppId,
    #[serde(rename = "userName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_userName: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_FeishuAccountState, "state",
    V0(N_20_T_FeishuAccountState_V0) => ["unchecked", "not-installed", "unconfigured"],
    V1(N_20_T_FeishuAccountState_V1) => ["signed-out", "unverified"],
    V2(N_20_T_FeishuAccountState_V2) => ["connected"],
);
impl T_FeishuAccountState {
    pub fn from_connected(f_appId: T_FeishuAppId, f_userName: MaybeMissing<WireText>) -> Self { Self::V2(N_20_T_FeishuAccountState_V2 { f_state: N_28_N_20_T_FeishuAccountState_V2_f_state::V0, f_appId, f_userName }) }
}
crate::wire_choices!(T_FeishuOperationKind, V0 => "check", V1 => "link-app", V2 => "sign-in", V3 => "sign-out");
crate::wire_choices!(T_FeishuPhase, V0 => "downloading", V1 => "configuring", V2 => "authorizing", V3 => "verifying", V4 => "signing-out");
crate::wire_choices!(T_FeishuCommand, V0 => "config-init", V1 => "auth-status", V2 => "auth-login", V3 => "auth-logout");
