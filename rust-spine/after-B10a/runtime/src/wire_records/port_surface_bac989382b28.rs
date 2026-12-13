#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SurfaceFoldReplacement {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "shadowedSeqs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shadowedSeqs: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
});
crate::named_wire_record!(T_SystemSurfaceNode {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "isEmpty", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isEmpty: bool,
});
crate::named_wire_record!(T_SessionSurface {
    #[serde(rename = "nodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nodes: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    #[serde(rename = "systemNodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_systemNodes: Vec<T_SystemSurfaceNode>,
    #[serde(rename = "replaceGeneration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replaceGeneration: WireNumber,
    #[serde(rename = "contentGeneration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contentGeneration: WireNumber,
});
