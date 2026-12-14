#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PageInput {
    #[serde(rename = "limit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_limit: MaybeMissing<WireNumber>,
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_SessionListInput {
    #[serde(rename = "limit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_limit: MaybeMissing<WireNumber>,
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
    #[serde(rename = "workspace_id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_workspace_id: MaybeMissing<WireText>,
    #[serde(rename = "archived", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_archived: MaybeMissing<bool>,
});
