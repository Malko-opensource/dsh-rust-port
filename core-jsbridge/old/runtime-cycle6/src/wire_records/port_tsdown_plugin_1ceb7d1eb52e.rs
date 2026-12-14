#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_21_T_TypertPluginOptions_f_mode, V0 => "package", V1 => "workspace");
crate::named_wire_record!(T_TypertPluginOptions {
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<N_21_T_TypertPluginOptions_f_mode>,
    #[serde(rename = "faces", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_faces: MaybeMissing<Vec<crate::wire_records::port_model_b26d376d0d3d::T_TypertFace>>,
});
