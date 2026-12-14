#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_BindingInspection {
    #[serde(rename = "snapshot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_snapshot: crate::wire_records::port_types_98187d984ce7::T_PtcJsonValue,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
