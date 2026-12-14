#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_WorkspaceId = crate::brands::port_types_381bc5a81bb4::T_WorkspaceId;
crate::named_wire_record!(T_SessionActivityItem {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
