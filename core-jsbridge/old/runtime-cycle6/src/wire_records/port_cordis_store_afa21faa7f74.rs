#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CordisTreeStoreOptions {
    #[serde(rename = "maxNodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxNodes: WireNumber,
    #[serde(rename = "maxDisconnectedTrees", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDisconnectedTrees: WireNumber,
});
pub use crate::wire_records::port_projector_545191904c65::T_CordisTreeSourceConnection as T_CordisTreeSourceConnection;
