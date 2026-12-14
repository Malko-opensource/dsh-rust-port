#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_28_T_SessionFormatJsonPrimitive_present, Bool(bool), Number(WireNumber), Text(WireText));
pub type T_SessionFormatJsonPrimitive = Nullable<N_28_T_SessionFormatJsonPrimitive_present>;
pub type T_SessionFormatJsonValue = crate::wire_json::WireJson;
pub type T_SessionFormatJsonObject = crate::wire::WireMap<T_SessionFormatJsonValue>;
crate::wire_choices!(T_SessionFormatRecovery, V0 => "strict", V1 => "recoverable");
crate::wire_choices!(N_29_T_SessionFormatRestoreOptions_f_validation, V0 => "transformed", V1 => "current");
crate::named_wire_record!(T_SessionFormatRestoreOptions {
    #[serde(rename = "recovery", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recovery: T_SessionFormatRecovery,
    #[serde(rename = "validation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_validation: N_29_T_SessionFormatRestoreOptions_f_validation,
});
