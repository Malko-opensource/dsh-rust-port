#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_24_T_ConfigSchemaDiagnostic_f_level, V0 => "warning", V1 => "error");
crate::named_wire_record!(T_ConfigSchemaDiagnostic {
    #[serde(rename = "level", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_level: N_24_T_ConfigSchemaDiagnostic_f_level,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_19_T_ConfigSchemaEntry_f_status, V0 => "schema", V1 => "partial", V2 => "absent", V3 => "unsupported", V4 => "error");
crate::wire_choices!(N_19_T_ConfigSchemaEntry_f_tree, V0 => "group", V1 => "include");
crate::named_wire_record!(T_ConfigSchemaEntry {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_id: MaybeMissing<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_19_T_ConfigSchemaEntry_f_status,
    #[serde(rename = "configRef", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_configRef: MaybeMissing<WireText>,
    #[serde(rename = "tree", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tree: MaybeMissing<N_19_T_ConfigSchemaEntry_f_tree>,
});
