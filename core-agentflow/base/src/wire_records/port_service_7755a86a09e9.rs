#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_FrameTx = crate::brands::port_service_7755a86a09e9::T_FrameTx;
crate::named_wire_record!(T_FrameChannel {
    #[serde(rename = "tx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tx: T_FrameTx,
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
});
