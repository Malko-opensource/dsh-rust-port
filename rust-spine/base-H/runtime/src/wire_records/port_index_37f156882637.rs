#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "task", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_task: MaybeMissing<WireText>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<WireText>,
    #[serde(rename = "json", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_json: MaybeMissing<bool>,
    #[serde(rename = "permissionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_permissionMode: MaybeMissing<WireText>,
    #[serde(rename = "approvalPolicy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvalPolicy: MaybeMissing<crate::wire_records::port_index_0f5386d38af1::T_ApprovalPolicy>,
});
