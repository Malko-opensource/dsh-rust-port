#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceTypertGeneratorOptions {
    #[serde(rename = "checkDiagnostics", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_checkDiagnostics: MaybeMissing<bool>,
    #[serde(rename = "rejectBuildOutputs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_rejectBuildOutputs: MaybeMissing<bool>,
});
