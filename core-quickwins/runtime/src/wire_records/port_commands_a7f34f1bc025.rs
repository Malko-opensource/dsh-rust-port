#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_CordisTreeGetQuery_f_op, V0 => "cordis-tree/get");
crate::named_wire_record!(T_CordisTreeGetQuery {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_20_T_CordisTreeGetQuery_f_op,
});
pub type T_InspectorQuery = T_CordisTreeGetQuery;
crate::wire_choices!(N_21_T_InspectorQueryError_f_code, V0 => "invalid-request", V1 => "stale-source", V2 => "result-too-large", V3 => "internal-error");
crate::named_wire_record!(T_InspectorQueryError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_21_T_InspectorQueryError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
