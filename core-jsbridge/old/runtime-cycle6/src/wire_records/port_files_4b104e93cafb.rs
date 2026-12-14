#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_InstructionFile {
    #[serde(rename = "absolutePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absolutePath: WireText,
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
});
crate::named_wire_record!(T_LoadedInstructionFile {
    #[serde(rename = "absolutePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absolutePath: WireText,
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<crate::brands::port_types_abcc7d84842f::T_FsVersion>,
});
crate::named_wire_record!(T_ProbedInstructionFile {
    #[serde(rename = "absolutePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absolutePath: WireText,
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::brands::port_types_abcc7d84842f::T_FsVersion,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_RenderedInstructionSet {
    #[serde(rename = "rendered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rendered: crate::wire_records::port_render_152c338722fa::T_RenderedAgentInstructions,
    #[serde(rename = "observed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_observed: Vec<T_LoadedInstructionFile>,
    #[serde(rename = "deduped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deduped: Vec<T_LoadedInstructionFile>,
    #[serde(rename = "included", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_included: Vec<T_LoadedInstructionFile>,
});
crate::wire_choices!(N_31_N_23_T_ScopeInstructionProbe_V0_f_kind, V0 => "present");
crate::named_wire_record!(N_23_T_ScopeInstructionProbe_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScopeInstructionProbe_V0_f_kind,
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: T_ProbedInstructionFile,
});
crate::wire_choices!(N_31_N_23_T_ScopeInstructionProbe_V1_f_kind, V0 => "absent");
crate::named_wire_record!(N_23_T_ScopeInstructionProbe_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScopeInstructionProbe_V1_f_kind,
});
crate::wire_choices!(N_31_N_23_T_ScopeInstructionProbe_V2_f_kind, V0 => "unavailable");
crate::named_wire_record!(N_23_T_ScopeInstructionProbe_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScopeInstructionProbe_V2_f_kind,
});
crate::tagged_wire_union!(T_ScopeInstructionProbe, "kind",
    V0(N_23_T_ScopeInstructionProbe_V0) => ["present"],
    V1(N_23_T_ScopeInstructionProbe_V1) => ["absent"],
    V2(N_23_T_ScopeInstructionProbe_V2) => ["unavailable"],
);
impl T_ScopeInstructionProbe {
    pub fn from_present(f_file: T_ProbedInstructionFile) -> Self { Self::V0(N_23_T_ScopeInstructionProbe_V0 { f_kind: N_31_N_23_T_ScopeInstructionProbe_V0_f_kind::V0, f_file }) }
    pub fn from_absent() -> Self { Self::V1(N_23_T_ScopeInstructionProbe_V1 { f_kind: N_31_N_23_T_ScopeInstructionProbe_V1_f_kind::V0 }) }
    pub fn from_unavailable() -> Self { Self::V2(N_23_T_ScopeInstructionProbe_V2 { f_kind: N_31_N_23_T_ScopeInstructionProbe_V2_f_kind::V0 }) }
}
