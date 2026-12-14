#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ShadowPriceClaim {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireNumber,
});
