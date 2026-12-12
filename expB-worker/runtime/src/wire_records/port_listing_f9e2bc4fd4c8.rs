#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_ClientRequirement_V0_f_kind, V0 => "none");
crate::named_wire_record!(N_19_T_ClientRequirement_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ClientRequirement_V0_f_kind,
});
crate::wire_choices!(N_27_N_19_T_ClientRequirement_V1_f_kind, V0 => "min-version");
crate::named_wire_record!(N_19_T_ClientRequirement_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ClientRequirement_V1_f_kind,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::wire_choices!(N_27_N_19_T_ClientRequirement_V2_f_kind, V0 => "invalid");
crate::named_wire_record!(N_19_T_ClientRequirement_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ClientRequirement_V2_f_kind,
});
crate::tagged_wire_union!(T_ClientRequirement, "kind",
    V0(N_19_T_ClientRequirement_V0) => ["none"],
    V1(N_19_T_ClientRequirement_V1) => ["min-version"],
    V2(N_19_T_ClientRequirement_V2) => ["invalid"],
);
impl T_ClientRequirement {
    pub fn from_none() -> Self { Self::V0(N_19_T_ClientRequirement_V0 { f_kind: N_27_N_19_T_ClientRequirement_V0_f_kind::V0 }) }
    pub fn from_invalid() -> Self { Self::V2(N_19_T_ClientRequirement_V2 { f_kind: N_27_N_19_T_ClientRequirement_V2_f_kind::V0 }) }
}
