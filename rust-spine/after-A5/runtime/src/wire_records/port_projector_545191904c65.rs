#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_36_N_28_T_CordisTreeSourceConnection_V0_f_state, V0 => "connected");
crate::named_wire_record!(N_28_T_CordisTreeSourceConnection_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_36_N_28_T_CordisTreeSourceConnection_V0_f_state,
});
crate::wire_choices!(N_36_N_28_T_CordisTreeSourceConnection_V1_f_state, V0 => "disconnected");
crate::named_wire_record!(N_28_T_CordisTreeSourceConnection_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_36_N_28_T_CordisTreeSourceConnection_V1_f_state,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_CordisTreeSourceConnection, "state",
    V0(N_28_T_CordisTreeSourceConnection_V0) => ["connected"],
    V1(N_28_T_CordisTreeSourceConnection_V1) => ["disconnected"],
);
impl T_CordisTreeSourceConnection {
    pub fn from_connected() -> Self { Self::V0(N_28_T_CordisTreeSourceConnection_V0 { f_state: N_36_N_28_T_CordisTreeSourceConnection_V0_f_state::V0 }) }
    pub fn from_disconnected(f_reason: WireText) -> Self { Self::V1(N_28_T_CordisTreeSourceConnection_V1 { f_state: N_36_N_28_T_CordisTreeSourceConnection_V1_f_state::V0, f_reason }) }
}
crate::named_wire_record!(T_CordisTreeSource {
    #[serde(rename = "sourceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceId: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: crate::wire_records::port_model_0cb0c690ba55::T_CordisRuntimeSourceKind,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
