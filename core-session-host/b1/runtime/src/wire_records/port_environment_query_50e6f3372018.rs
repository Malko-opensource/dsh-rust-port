#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_MissingReason, V0 => "unavailable", V1 => "invalid-value", V2 => "query-failed", V3 => "timeout", V4 => "output-limit", V5 => "unsupported");
crate::wire_choices!(N_21_N_13_T_QueryResult_V0_f_kind, V0 => "value");
crate::named_wire_record!(N_13_T_QueryResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_QueryResult_V0_f_kind,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
});
crate::wire_choices!(N_21_N_13_T_QueryResult_V1_f_kind, V0 => "missing");
crate::named_wire_record!(N_13_T_QueryResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_QueryResult_V1_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_MissingReason,
});
crate::tagged_wire_union!(T_QueryResult, "kind",
    V0(N_13_T_QueryResult_V0) => ["value"],
    V1(N_13_T_QueryResult_V1) => ["missing"],
);
impl T_QueryResult {
    pub fn from_value(f_stdout: WireText) -> Self { Self::V0(N_13_T_QueryResult_V0 { f_kind: N_21_N_13_T_QueryResult_V0_f_kind::V0, f_stdout }) }
    pub fn from_missing(f_reason: T_MissingReason) -> Self { Self::V1(N_13_T_QueryResult_V1 { f_kind: N_21_N_13_T_QueryResult_V1_f_kind::V0, f_reason }) }
}
