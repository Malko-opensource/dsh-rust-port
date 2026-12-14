#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorktreeProjectionState {
    #[serde(rename = "created", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_created: Vec<crate::wire_records::port_types_8600227458c9::T_WorktreeCreation>,
    #[serde(rename = "entered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entered: Vec<crate::wire_records::port_types_8600227458c9::T_EnteredWorktree>,
    #[serde(rename = "inheritedEventCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inheritedEventCount: WireNumber,
});
