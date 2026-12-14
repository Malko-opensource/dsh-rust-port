#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_ParsedInstallSpec_V0_f_kind, V0 => "registry");
crate::named_wire_record!(N_19_T_ParsedInstallSpec_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ParsedInstallSpec_V0_f_kind,
    #[serde(rename = "spec", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_spec: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "range", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_range: MaybeMissing<WireText>,
});
crate::wire_choices!(N_27_N_19_T_ParsedInstallSpec_V1_f_kind, V0 => "path");
crate::named_wire_record!(N_19_T_ParsedInstallSpec_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ParsedInstallSpec_V1_f_kind,
    #[serde(rename = "spec", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_spec: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::wire_choices!(N_27_N_19_T_ParsedInstallSpec_V2_f_kind, V0 => "tarball");
crate::named_wire_record!(N_19_T_ParsedInstallSpec_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ParsedInstallSpec_V2_f_kind,
    #[serde(rename = "spec", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_spec: WireText,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<WireText>,
});
crate::wire_choices!(N_27_N_19_T_ParsedInstallSpec_V3_f_kind, V0 => "git");
crate::named_wire_record!(N_19_T_ParsedInstallSpec_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ParsedInstallSpec_V3_f_kind,
    #[serde(rename = "spec", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_spec: WireText,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
});
crate::tagged_wire_union!(T_ParsedInstallSpec, "kind",
    V0(N_19_T_ParsedInstallSpec_V0) => ["registry"],
    V1(N_19_T_ParsedInstallSpec_V1) => ["path"],
    V2(N_19_T_ParsedInstallSpec_V2) => ["tarball"],
    V3(N_19_T_ParsedInstallSpec_V3) => ["git"],
);
impl T_ParsedInstallSpec {
    pub fn from_registry(f_spec: WireText, f_name: WireText, f_range: MaybeMissing<WireText>) -> Self { Self::V0(N_19_T_ParsedInstallSpec_V0 { f_kind: N_27_N_19_T_ParsedInstallSpec_V0_f_kind::V0, f_spec, f_name, f_range }) }
    pub fn from_path(f_spec: WireText, f_path: WireText) -> Self { Self::V1(N_19_T_ParsedInstallSpec_V1 { f_kind: N_27_N_19_T_ParsedInstallSpec_V1_f_kind::V0, f_spec, f_path }) }
    pub fn from_tarball(f_spec: WireText, f_path: MaybeMissing<WireText>, f_host: MaybeMissing<WireText>) -> Self { Self::V2(N_19_T_ParsedInstallSpec_V2 { f_kind: N_27_N_19_T_ParsedInstallSpec_V2_f_kind::V0, f_spec, f_path, f_host }) }
    pub fn from_git(f_spec: WireText, f_host: WireText) -> Self { Self::V3(N_19_T_ParsedInstallSpec_V3 { f_kind: N_27_N_19_T_ParsedInstallSpec_V3_f_kind::V0, f_spec, f_host }) }
}
