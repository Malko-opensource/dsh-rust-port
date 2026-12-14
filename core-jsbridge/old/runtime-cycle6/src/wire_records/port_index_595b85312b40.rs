#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_providerName: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "permissionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_permissionMode: MaybeMissing<crate::wire_records::port_run_4e4a529bc489::T_ClaudeCodePermissionMode>,
    #[serde(rename = "disposeGraceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disposeGraceMs: MaybeMissing<WireNumber>,
});
