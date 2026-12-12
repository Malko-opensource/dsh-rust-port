#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceWorkerRequest {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "faces", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_faces: MaybeMissing<Vec<crate::wire_records::port_model_b26d376d0d3d::T_TypertFace>>,
    #[serde(rename = "options", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_options: crate::wire_records::port_workspace_a513283786b3::T_WorkspaceTypertGeneratorOptions,
});
