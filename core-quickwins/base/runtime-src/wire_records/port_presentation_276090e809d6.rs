#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_MetaLineMatch {
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
});
crate::named_wire_record!(T_MetaFileMatches {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "matches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_matches: Vec<T_MetaLineMatch>,
});
crate::wire_choices!(N_20_N_12_T_SearchMeta_V0_f_shape, V0 => "matches");
crate::named_wire_record!(N_12_T_SearchMeta_V0 {
    #[serde(rename = "shape", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shape: N_20_N_12_T_SearchMeta_V0_f_shape,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_MetaFileMatches>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::wire_choices!(N_20_N_12_T_SearchMeta_V1_f_shape, V0 => "paths");
crate::named_wire_record!(N_12_T_SearchMeta_V1 {
    #[serde(rename = "shape", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shape: N_20_N_12_T_SearchMeta_V1_f_shape,
    #[serde(rename = "paths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_paths: Vec<WireText>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::tagged_wire_union!(T_SearchMeta, "shape",
    V0(N_12_T_SearchMeta_V0) => ["matches"],
    V1(N_12_T_SearchMeta_V1) => ["paths"],
);
impl T_SearchMeta {
    pub fn from_matches(f_files: Vec<T_MetaFileMatches>, f_truncated: bool, f_total: WireNumber) -> Self { Self::V0(N_12_T_SearchMeta_V0 { f_shape: N_20_N_12_T_SearchMeta_V0_f_shape::V0, f_files, f_truncated, f_total }) }
    pub fn from_paths(f_paths: Vec<WireText>, f_truncated: bool, f_total: WireNumber) -> Self { Self::V1(N_12_T_SearchMeta_V1 { f_shape: N_20_N_12_T_SearchMeta_V1_f_shape::V0, f_paths, f_truncated, f_total }) }
}
