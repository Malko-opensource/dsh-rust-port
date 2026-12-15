#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Comparison {
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<crate::wire_records::port_types_ab6d29b79d4f::T_WorkspaceDiffHunk>,
    #[serde(rename = "coarse", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_coarse: bool,
    #[serde(rename = "added", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_added: WireNumber,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: WireNumber,
});
