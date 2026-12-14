#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionToolResultRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
});
crate::named_wire_record!(N_24_T_SessionToolResultValue_V0 {
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: False,
});
crate::named_wire_record!(N_24_T_SessionToolResultValue_V1 {
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
});
crate::tagged_wire_union!(T_SessionToolResultValue, "available", bool;
    V0(N_24_T_SessionToolResultValue_V0) => [false],
    V1(N_24_T_SessionToolResultValue_V1) => [true],
);
impl T_SessionToolResultValue {
    pub fn from_false() -> Self { Self::V0(N_24_T_SessionToolResultValue_V0 { f_available: crate::wire::LiteralBool::<false> }) }
    pub fn from_true(f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue) -> Self { Self::V1(N_24_T_SessionToolResultValue_V1 { f_available: crate::wire::LiteralBool::<true>, f_value }) }
}
