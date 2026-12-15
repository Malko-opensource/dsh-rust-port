#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_SkillResourceBase_V0_f_kind, V0 => "directory");
crate::named_wire_record!(N_19_T_SkillResourceBase_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_SkillResourceBase_V0_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::wire_choices!(N_27_N_19_T_SkillResourceBase_V1_f_kind, V0 => "url");
crate::named_wire_record!(N_19_T_SkillResourceBase_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_SkillResourceBase_V1_f_kind,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::wire_choices!(N_27_N_19_T_SkillResourceBase_V2_f_kind, V0 => "opaque");
crate::named_wire_record!(N_19_T_SkillResourceBase_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_SkillResourceBase_V2_f_kind,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::tagged_wire_union!(T_SkillResourceBase, "kind",
    V0(N_19_T_SkillResourceBase_V0) => ["directory"],
    V1(N_19_T_SkillResourceBase_V1) => ["url"],
    V2(N_19_T_SkillResourceBase_V2) => ["opaque"],
);
impl T_SkillResourceBase {
    pub fn from_directory(f_path: WireText) -> Self { Self::V0(N_19_T_SkillResourceBase_V0 { f_kind: N_27_N_19_T_SkillResourceBase_V0_f_kind::V0, f_path }) }
    pub fn from_url(f_url: WireText) -> Self { Self::V1(N_19_T_SkillResourceBase_V1 { f_kind: N_27_N_19_T_SkillResourceBase_V1_f_kind::V0, f_url }) }
    pub fn from_opaque(f_description: WireText) -> Self { Self::V2(N_19_T_SkillResourceBase_V2 { f_kind: N_27_N_19_T_SkillResourceBase_V2_f_kind::V0, f_description }) }
}
crate::named_wire_record!(T_SkillInvocationPolicy {
    #[serde(rename = "modelInvocable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modelInvocable: bool,
    #[serde(rename = "userInvocable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_userInvocable: bool,
});
crate::wire_choices!(N_23_T_SkillInvocationSource_f_kind, V0 => "skill-invocation");
crate::wire_choices!(N_23_T_SkillInvocationSource_f_form, V0 => "instructions");
crate::named_wire_record!(T_SkillInvocationSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_SkillInvocationSource_f_kind,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_23_T_SkillInvocationSource_f_form,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "collectCacheMaxEntries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_collectCacheMaxEntries: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_error_8e76217d46da::T_SkillErrorCode as T_SkillErrorCode;
