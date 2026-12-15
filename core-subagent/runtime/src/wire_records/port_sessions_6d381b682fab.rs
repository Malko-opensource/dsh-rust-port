#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StoredReset {
    #[serde(rename = "replaced", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replaced: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "fromGeneration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fromGeneration: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
});
