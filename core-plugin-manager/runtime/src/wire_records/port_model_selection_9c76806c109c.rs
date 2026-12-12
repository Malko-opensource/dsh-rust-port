#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ModelSelectionProjectionState {
    #[serde(rename = "lastUsed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastUsed: Nullable<crate::wire_records::port_types_b1838fcc2826::T_ModelSelection>,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: Nullable<crate::wire_records::port_types_b1838fcc2826::T_ModelSelection>,
});
