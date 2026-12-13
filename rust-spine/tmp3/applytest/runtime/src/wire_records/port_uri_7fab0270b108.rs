#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ParsedSessionReferenceText {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "references", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_references: Vec<crate::wire_records::port_types_64d3297c008e::T_SessionReferenceInput>,
});
