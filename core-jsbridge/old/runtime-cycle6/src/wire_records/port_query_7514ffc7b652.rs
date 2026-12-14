#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_QueryLimits {
    #[serde(rename = "defaultLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultLimit: WireNumber,
    #[serde(rename = "maxLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLimit: WireNumber,
});
crate::wire_shape_union!(N_24_N_10_T_SqlWhere_f_params_item, Text(WireText), Number(WireNumber));
crate::named_wire_record!(T_SqlWhere {
    #[serde(rename = "sql", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sql: WireText,
    #[serde(rename = "params", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_params: Vec<N_24_N_10_T_SqlWhere_f_params_item>,
    #[serde(rename = "predicateCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_predicateCount: WireNumber,
});
