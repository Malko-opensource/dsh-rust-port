#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ConnectorOperationId = crate::brands::port_types_822f756e8f6c::T_ConnectorOperationId;
crate::wire_choices!(T_ConnectorAccountPhase, V0 => "checking", V1 => "connecting", V2 => "connected", V3 => "disconnected", V4 => "unavailable");
crate::wire_choices!(N_33_N_25_T_ConnectorAccountCommand_V0_f_kind, V0 => "start");
crate::named_wire_record!(N_25_T_ConnectorAccountCommand_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_25_T_ConnectorAccountCommand_V0_f_kind,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: WireText,
});
crate::wire_choices!(N_33_N_25_T_ConnectorAccountCommand_V1_f_kind, V0 => "cancel");
crate::named_wire_record!(N_25_T_ConnectorAccountCommand_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_25_T_ConnectorAccountCommand_V1_f_kind,
});
crate::wire_choices!(N_33_N_25_T_ConnectorAccountCommand_V2_f_kind, V0 => "open");
crate::named_wire_record!(N_25_T_ConnectorAccountCommand_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_25_T_ConnectorAccountCommand_V2_f_kind,
});
crate::tagged_wire_union!(T_ConnectorAccountCommand, "kind",
    V0(N_25_T_ConnectorAccountCommand_V0) => ["start"],
    V1(N_25_T_ConnectorAccountCommand_V1) => ["cancel"],
    V2(N_25_T_ConnectorAccountCommand_V2) => ["open"],
);
impl T_ConnectorAccountCommand {
    pub fn from_start(f_operation: WireText) -> Self { Self::V0(N_25_T_ConnectorAccountCommand_V0 { f_kind: N_33_N_25_T_ConnectorAccountCommand_V0_f_kind::V0, f_operation }) }
    pub fn from_cancel() -> Self { Self::V1(N_25_T_ConnectorAccountCommand_V1 { f_kind: N_33_N_25_T_ConnectorAccountCommand_V1_f_kind::V0 }) }
    pub fn from_open() -> Self { Self::V2(N_25_T_ConnectorAccountCommand_V2 { f_kind: N_33_N_25_T_ConnectorAccountCommand_V2_f_kind::V0 }) }
}
