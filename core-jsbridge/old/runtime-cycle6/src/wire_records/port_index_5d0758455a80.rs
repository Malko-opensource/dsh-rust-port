#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_SkillCatalogSource_f_kind, V0 => "skill-catalog");
crate::wire_choices!(N_20_T_SkillCatalogSource_f_form, V0 => "catalog");
crate::named_wire_record!(N_35_N_20_T_SkillCatalogSource_f_entries_item {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::named_wire_record!(T_SkillCatalogSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_T_SkillCatalogSource_f_kind,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_20_T_SkillCatalogSource_f_form,
    #[serde(rename = "update", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_update: MaybeMissing<True>,
    #[serde(rename = "incomplete", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_incomplete: MaybeMissing<True>,
    #[serde(rename = "entries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entries: Vec<N_35_N_20_T_SkillCatalogSource_f_entries_item>,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "catalogDescriptionMaxLength", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_catalogDescriptionMaxLength: MaybeMissing<WireNumber>,
    #[serde(rename = "excludedSkills", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_excludedSkills: MaybeMissing<Vec<WireText>>,
});
