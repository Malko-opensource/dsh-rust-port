#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PricedSurface {
    #[serde(rename = "nodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nodes: Vec<crate::wire_records::port_types_08fd8af6d70a::T_TokenSurfaceNode>,
    #[serde(rename = "surfaceTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_surfaceTokens: WireNumber,
});
