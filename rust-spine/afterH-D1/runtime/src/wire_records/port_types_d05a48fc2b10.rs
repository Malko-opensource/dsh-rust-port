#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionReadState {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "completedTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completedTurn: WireNumber,
    #[serde(rename = "failed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failed: bool,
    #[serde(rename = "readTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readTurn: WireNumber,
    #[serde(rename = "manualUnread", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_manualUnread: bool,
});
crate::wire_choices!(N_27_N_19_T_SessionReadAction_V0_f_type, V0 => "unread");
crate::named_wire_record!(N_19_T_SessionReadAction_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_SessionReadAction_V0_f_type,
});
crate::wire_choices!(N_27_N_19_T_SessionReadAction_V1_f_type, V0 => "read", V1 => "acknowledge");
crate::named_wire_record!(N_19_T_SessionReadAction_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_SessionReadAction_V1_f_type,
    #[serde(rename = "throughTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_throughTurn: WireNumber,
});
crate::tagged_wire_union!(T_SessionReadAction, "type",
    V0(N_19_T_SessionReadAction_V0) => ["unread"],
    V1(N_19_T_SessionReadAction_V1) => ["read", "acknowledge"],
);
impl T_SessionReadAction {
    pub fn from_unread() -> Self { Self::V0(N_19_T_SessionReadAction_V0 { f_type: N_27_N_19_T_SessionReadAction_V0_f_type::V0 }) }
}
crate::wire_choices!(N_26_N_18_T_SessionReadFrame_V0_f_type, V0 => "baseline");
crate::named_wire_record!(N_18_T_SessionReadFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_SessionReadFrame_V0_f_type,
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_SessionReadState>,
});
crate::wire_choices!(N_26_N_18_T_SessionReadFrame_V1_f_type, V0 => "changed");
crate::named_wire_record!(N_18_T_SessionReadFrame_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_SessionReadFrame_V1_f_type,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_SessionReadState,
});
crate::tagged_wire_union!(T_SessionReadFrame, "type",
    V0(N_18_T_SessionReadFrame_V0) => ["baseline"],
    V1(N_18_T_SessionReadFrame_V1) => ["changed"],
);
impl T_SessionReadFrame {
    pub fn from_baseline(f_items: Vec<T_SessionReadState>) -> Self { Self::V0(N_18_T_SessionReadFrame_V0 { f_type: N_26_N_18_T_SessionReadFrame_V0_f_type::V0, f_items }) }
    pub fn from_changed(f_state: T_SessionReadState) -> Self { Self::V1(N_18_T_SessionReadFrame_V1 { f_type: N_26_N_18_T_SessionReadFrame_V1_f_type::V0, f_state }) }
}
