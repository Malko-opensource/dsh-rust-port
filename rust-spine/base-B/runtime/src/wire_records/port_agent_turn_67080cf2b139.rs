#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_T_FixtureTurnResult_f_type, V0 => "result");
crate::named_wire_record!(T_FixtureTurnResult {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_19_T_FixtureTurnResult_f_type,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: WireText,
    #[serde(rename = "usage", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_usage: MaybeMissing<crate::wire_records::port_types_bc0471a62bde::T_TokenUsage>,
});
