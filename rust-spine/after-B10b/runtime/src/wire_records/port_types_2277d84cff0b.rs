#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_30_N_22_T_RemoteAccessDecision_V0_f_kind, V0 => "allow");
crate::named_wire_record!(N_22_T_RemoteAccessDecision_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_RemoteAccessDecision_V0_f_kind,
});
crate::wire_choices!(N_30_N_22_T_RemoteAccessDecision_V1_f_kind, V0 => "deny");
crate::named_wire_record!(N_22_T_RemoteAccessDecision_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_RemoteAccessDecision_V1_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_RemoteAccessDecision, "kind",
    V0(N_22_T_RemoteAccessDecision_V0) => ["allow"],
    V1(N_22_T_RemoteAccessDecision_V1) => ["deny"],
);
impl T_RemoteAccessDecision {
    pub fn from_allow() -> Self { Self::V0(N_22_T_RemoteAccessDecision_V0 { f_kind: N_30_N_22_T_RemoteAccessDecision_V0_f_kind::V0 }) }
    pub fn from_deny(f_reason: WireText) -> Self { Self::V1(N_22_T_RemoteAccessDecision_V1 { f_kind: N_30_N_22_T_RemoteAccessDecision_V1_f_kind::V0, f_reason }) }
}
crate::named_wire_record!(T_RemoteAccessDeniedDetails {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
