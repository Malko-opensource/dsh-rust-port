#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_31_N_23_T_InspectorRealmContext_V0_f_kind, V0 => "native");
crate::named_wire_record!(N_23_T_InspectorRealmContext_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_InspectorRealmContext_V0_f_kind,
});
crate::wire_choices!(N_31_N_23_T_InspectorRealmContext_V1_f_kind, V0 => "synthetic");
crate::named_wire_record!(N_23_T_InspectorRealmContext_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_InspectorRealmContext_V1_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireNumber,
    #[serde(rename = "uniqueId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uniqueId: WireText,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
});
crate::tagged_wire_union!(T_InspectorRealmContext, "kind",
    V0(N_23_T_InspectorRealmContext_V0) => ["native"],
    V1(N_23_T_InspectorRealmContext_V1) => ["synthetic"],
);
impl T_InspectorRealmContext {
    pub fn from_native() -> Self { Self::V0(N_23_T_InspectorRealmContext_V0 { f_kind: N_31_N_23_T_InspectorRealmContext_V0_f_kind::V0 }) }
    pub fn from_synthetic(f_id: WireNumber, f_uniqueId: WireText, f_origin: WireText) -> Self { Self::V1(N_23_T_InspectorRealmContext_V1 { f_kind: N_31_N_23_T_InspectorRealmContext_V1_f_kind::V0, f_id, f_uniqueId, f_origin }) }
}
