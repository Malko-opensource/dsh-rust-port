#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_AnalysisMode, V0 => "check", V1 => "write");
crate::named_wire_record!(T_DiscoveredTypertPackage {
    #[serde(rename = "package", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_package: WireText,
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "faces", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_faces: Vec<crate::wire_records::port_model_b26d376d0d3d::T_TypertFace>,
});
