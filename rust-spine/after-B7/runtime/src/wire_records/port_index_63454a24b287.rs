#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<crate::wire_records::port_index_445cce11aec6::T_SandboxMode>,
    #[serde(rename = "workspaceRoot", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_workspaceRoot: MaybeMissing<WireText>,
    #[serde(rename = "additionalWritableRoots", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_additionalWritableRoots: MaybeMissing<Vec<WireText>>,
});
