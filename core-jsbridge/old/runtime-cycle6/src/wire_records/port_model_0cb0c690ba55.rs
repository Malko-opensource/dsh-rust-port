#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CordisRuntimeSourceKind, V0 => "host", V1 => "client");
crate::wire_choices!(N_33_N_25_T_CordisRuntimeConnection_V0_f_state, V0 => "connected");
crate::named_wire_record!(N_25_T_CordisRuntimeConnection_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_33_N_25_T_CordisRuntimeConnection_V0_f_state,
});
crate::wire_choices!(N_33_N_25_T_CordisRuntimeConnection_V1_f_state, V0 => "disconnected");
crate::named_wire_record!(N_25_T_CordisRuntimeConnection_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_33_N_25_T_CordisRuntimeConnection_V1_f_state,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_CordisRuntimeConnection, "state",
    V0(N_25_T_CordisRuntimeConnection_V0) => ["connected"],
    V1(N_25_T_CordisRuntimeConnection_V1) => ["disconnected"],
);
impl T_CordisRuntimeConnection {
    pub fn from_connected() -> Self { Self::V0(N_25_T_CordisRuntimeConnection_V0 { f_state: N_33_N_25_T_CordisRuntimeConnection_V0_f_state::V0 }) }
    pub fn from_disconnected(f_reason: WireText) -> Self { Self::V1(N_25_T_CordisRuntimeConnection_V1 { f_state: N_33_N_25_T_CordisRuntimeConnection_V1_f_state::V0, f_reason }) }
}
