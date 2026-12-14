#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_WorkspaceId = crate::brands::port_types_381bc5a81bb4::T_WorkspaceId;
crate::named_wire_record!(T_SessionActivityRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_ArchiveSessionOptions {
    #[serde(rename = "stopActivity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopActivity: MaybeMissing<bool>,
});
pub use crate::wire_records::port_types_381bc5a81bb4::T_SessionActivityItem as T_SessionActivityItem;
