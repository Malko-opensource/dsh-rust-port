#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_13_T_TimingState_f_active {
    #[serde(rename = "since", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_since: WireNumber,
    #[serde(rename = "through", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_through: WireNumber,
});
crate::named_wire_record!(T_TimingState {
    #[serde(rename = "settledMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_settledMs: WireNumber,
    #[serde(rename = "active", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_active: MaybeMissing<N_13_T_TimingState_f_active>,
    #[serde(rename = "pendingTurnStart", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pendingTurnStart: MaybeMissing<WireNumber>,
    #[serde(rename = "descriptorSeen", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_descriptorSeen: bool,
    #[serde(rename = "lastTurnCompleted", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastTurnCompleted: MaybeMissing<bool>,
});
crate::named_wire_record!(T_IdentityState {
    #[serde(rename = "identity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_identity: MaybeMissing<crate::wire_records::port_projection_types_a171470dbfc9::T_SubagentIdentityProjection>,
});
