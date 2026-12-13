#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OfficeFileFormats {
    #[serde(rename = "convert", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_convert: crate::wire_records::port_types_62812a51278a::T_OfficeConversionFormat,
    #[serde(rename = "recalculate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recalculate: crate::wire_records::port_types_62812a51278a::T_OfficeRecalculationFormat,
});
