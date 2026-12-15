#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_TypertFace, V0 => "host", V1 => "client");
crate::named_wire_record!(T_TypertDocTag {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "argument", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_argument: MaybeMissing<WireText>,
    #[serde(rename = "comment", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_comment: MaybeMissing<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_TypertDocumentation {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_TypertDocTag>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
});
crate::wire_choices!(N_19_T_TypertMemberModel_f_kind, V0 => "property", V1 => "method", V2 => "getter", V3 => "setter", V4 => "call", V5 => "construct", V6 => "index");
crate::named_wire_record!(T_TypertMemberModel {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_TypertMemberModel_f_kind,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_TypertTypeModel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "declaration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_declaration: WireText,
});
crate::named_wire_record!(T_TypertServiceModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_TypertDocTag>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "exportName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exportName: WireText,
    #[serde(rename = "members", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_members: Vec<T_TypertMemberModel>,
    #[serde(rename = "types", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_types: Vec<T_TypertTypeModel>,
});
crate::named_wire_record!(T_TypertEventModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_TypertDocTag>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<WireText>,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
});
crate::named_wire_record!(T_TypertObjectModel {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<T_TypertDocTag>,
    #[serde(rename = "jsDoc", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jsDoc: MaybeMissing<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "exportName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exportName: WireText,
    #[serde(rename = "members", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_members: Vec<T_TypertMemberModel>,
    #[serde(rename = "types", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_types: Vec<T_TypertTypeModel>,
});
crate::named_wire_record!(T_TypertPackageModel {
    #[serde(rename = "services", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_services: Vec<T_TypertServiceModel>,
    #[serde(rename = "events", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_events: Vec<T_TypertEventModel>,
    #[serde(rename = "objects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objects: Vec<T_TypertObjectModel>,
});
crate::named_wire_record!(T_TypertPackageRecord {
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "face", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_face: T_TypertFace,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: T_TypertPackageModel,
});
crate::named_wire_record!(T_TypertSchemaFilter {
    #[serde(rename = "package", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_package: MaybeMissing<WireText>,
    #[serde(rename = "face", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_face: MaybeMissing<T_TypertFace>,
});
crate::named_wire_record!(T_TypertPackageFilter {
    #[serde(rename = "package", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_package: MaybeMissing<WireText>,
    #[serde(rename = "face", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_face: MaybeMissing<T_TypertFace>,
});
