#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_15_N_8_T_Source_V0_f_kind, V0 => "npm");
crate::named_wire_record!(N_8_T_Source_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_15_N_8_T_Source_V0_f_kind,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_15_N_8_T_Source_V1_f_kind, V0 => "git");
crate::named_wire_record!(N_8_T_Source_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_15_N_8_T_Source_V1_f_kind,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::tagged_wire_union!(T_Source, "kind",
    V0(N_8_T_Source_V0) => ["npm"],
    V1(N_8_T_Source_V1) => ["git"],
);
impl T_Source {
    pub fn from_npm(f_line: WireText, f_name: WireText) -> Self { Self::V0(N_8_T_Source_V0 { f_kind: N_15_N_8_T_Source_V0_f_kind::V0, f_line, f_name }) }
    pub fn from_git(f_line: WireText, f_url: WireText) -> Self { Self::V1(N_8_T_Source_V1 { f_kind: N_15_N_8_T_Source_V1_f_kind::V0, f_line, f_url }) }
}
