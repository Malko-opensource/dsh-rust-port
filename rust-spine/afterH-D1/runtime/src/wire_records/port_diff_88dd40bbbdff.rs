#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_12_T_FsDiffMeta_f_operation, V0 => "create", V1 => "update");
crate::named_wire_record!(T_FsDiffMeta {
    #[serde(rename = "diffs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diffs: Vec<crate::wire_records::port_presentation_7a79d814faa9::T_FileDiff>,
    #[serde(rename = "operation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_operation: MaybeMissing<N_12_T_FsDiffMeta_f_operation>,
});
