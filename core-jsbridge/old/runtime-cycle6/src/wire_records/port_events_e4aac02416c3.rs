#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_HookInvocation {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "point", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_point: WireText,
    #[serde(rename = "dialect", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dialect: crate::wire_records::port_types_63ac6492d75d::T_HookDialect,
    #[serde(rename = "handlerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handlerId: WireText,
    #[serde(rename = "matcher", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_matcher: MaybeMissing<WireText>,
});
