#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceView {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireText,
});
crate::named_wire_record!(T_WorkspaceCreateRequest {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::named_wire_record!(T_WorkspaceCreateValue {
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: T_WorkspaceView,
    #[serde(rename = "created", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_created: bool,
});
crate::named_wire_record!(T_WorkspaceRenameRequest {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
crate::named_wire_record!(T_WorkspaceValue {
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: T_WorkspaceView,
});
crate::named_wire_record!(T_WorkspaceDeleteRequest {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
});
crate::named_wire_record!(T_WorkspaceDeleteValue {
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: True,
});
crate::named_wire_record!(T_WorkspaceInsertBeforeRequest {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
    #[serde(rename = "beforeWorkspaceId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_beforeWorkspaceId: MaybeMissing<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
});
crate::named_wire_record!(T_WorkspaceOrderValue {
    #[serde(rename = "workspaceIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceIds: Vec<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
});
crate::named_wire_record!(T_WorkspaceInsertSessionBeforeRequest {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "beforeSessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_beforeSessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_WorkspaceArchiveSessionRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "stopActivity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopActivity: MaybeMissing<bool>,
});
crate::named_wire_record!(T_WorkspaceUnarchiveSessionRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_WorkspaceArchiveValue {
    #[serde(rename = "archivedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_WorkspacePinSessionRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_WorkspaceUnpinSessionRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_WorkspacePinValue {
    #[serde(rename = "pinnedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_WorkspaceBaseline {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_WorkspaceView>,
    #[serde(rename = "archivedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "pinnedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V0_f_type, V0 => "replace");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V0_f_type,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_WorkspaceBaseline,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V1_f_type, V0 => "upsert");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V1_f_type,
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: T_WorkspaceView,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V2_f_type, V0 => "remove");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V2_f_type,
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V3_f_type, V0 => "order");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V3 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V3_f_type,
    #[serde(rename = "workspaceIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceIds: Vec<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V4_f_type, V0 => "archived");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V4 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V4_f_type,
    #[serde(rename = "archivedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::wire_choices!(N_34_N_26_T_WorkspaceFollowIncrement_V5_f_type, V0 => "pinned");
crate::named_wire_record!(N_26_T_WorkspaceFollowIncrement_V5 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_34_N_26_T_WorkspaceFollowIncrement_V5_f_type,
    #[serde(rename = "pinnedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::tagged_wire_union!(T_WorkspaceFollowIncrement, "type",
    V0(N_26_T_WorkspaceFollowIncrement_V0) => ["replace"],
    V1(N_26_T_WorkspaceFollowIncrement_V1) => ["upsert"],
    V2(N_26_T_WorkspaceFollowIncrement_V2) => ["remove"],
    V3(N_26_T_WorkspaceFollowIncrement_V3) => ["order"],
    V4(N_26_T_WorkspaceFollowIncrement_V4) => ["archived"],
    V5(N_26_T_WorkspaceFollowIncrement_V5) => ["pinned"],
);
impl T_WorkspaceFollowIncrement {
    pub fn from_replace(f_value: T_WorkspaceBaseline) -> Self { Self::V0(N_26_T_WorkspaceFollowIncrement_V0 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V0_f_type::V0, f_value }) }
    pub fn from_upsert(f_workspace: T_WorkspaceView) -> Self { Self::V1(N_26_T_WorkspaceFollowIncrement_V1 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V1_f_type::V0, f_workspace }) }
    pub fn from_remove(f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId) -> Self { Self::V2(N_26_T_WorkspaceFollowIncrement_V2 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V2_f_type::V0, f_workspaceId }) }
    pub fn from_order(f_workspaceIds: Vec<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>) -> Self { Self::V3(N_26_T_WorkspaceFollowIncrement_V3 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V3_f_type::V0, f_workspaceIds }) }
    pub fn from_archived(f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>) -> Self { Self::V4(N_26_T_WorkspaceFollowIncrement_V4 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V4_f_type::V0, f_archivedSessionIds }) }
    pub fn from_pinned(f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>) -> Self { Self::V5(N_26_T_WorkspaceFollowIncrement_V5 { f_type: N_34_N_26_T_WorkspaceFollowIncrement_V5_f_type::V0, f_pinnedSessionIds }) }
}
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V0_f_type, V0 => "baseline");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V0_f_type,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_WorkspaceBaseline,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V1_f_type, V0 => "replace");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V1_f_type,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_WorkspaceBaseline,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V2_f_type, V0 => "upsert");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V2_f_type,
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: T_WorkspaceView,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V3_f_type, V0 => "remove");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V3 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V3_f_type,
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V4_f_type, V0 => "order");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V4 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V4_f_type,
    #[serde(rename = "workspaceIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceIds: Vec<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V5_f_type, V0 => "archived");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V5 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V5_f_type,
    #[serde(rename = "archivedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::wire_choices!(N_30_N_22_T_WorkspaceFollowFrame_V6_f_type, V0 => "pinned");
crate::named_wire_record!(N_22_T_WorkspaceFollowFrame_V6 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_WorkspaceFollowFrame_V6_f_type,
    #[serde(rename = "pinnedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::tagged_wire_union!(T_WorkspaceFollowFrame, "type",
    V0(N_22_T_WorkspaceFollowFrame_V0) => ["baseline"],
    V1(N_22_T_WorkspaceFollowFrame_V1) => ["replace"],
    V2(N_22_T_WorkspaceFollowFrame_V2) => ["upsert"],
    V3(N_22_T_WorkspaceFollowFrame_V3) => ["remove"],
    V4(N_22_T_WorkspaceFollowFrame_V4) => ["order"],
    V5(N_22_T_WorkspaceFollowFrame_V5) => ["archived"],
    V6(N_22_T_WorkspaceFollowFrame_V6) => ["pinned"],
);
impl T_WorkspaceFollowFrame {
    pub fn from_baseline(f_value: T_WorkspaceBaseline) -> Self { Self::V0(N_22_T_WorkspaceFollowFrame_V0 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V0_f_type::V0, f_value }) }
    pub fn from_replace(f_value: T_WorkspaceBaseline) -> Self { Self::V1(N_22_T_WorkspaceFollowFrame_V1 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V1_f_type::V0, f_value }) }
    pub fn from_upsert(f_workspace: T_WorkspaceView) -> Self { Self::V2(N_22_T_WorkspaceFollowFrame_V2 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V2_f_type::V0, f_workspace }) }
    pub fn from_remove(f_workspaceId: crate::brands::port_types_381bc5a81bb4::T_WorkspaceId) -> Self { Self::V3(N_22_T_WorkspaceFollowFrame_V3 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V3_f_type::V0, f_workspaceId }) }
    pub fn from_order(f_workspaceIds: Vec<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>) -> Self { Self::V4(N_22_T_WorkspaceFollowFrame_V4 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V4_f_type::V0, f_workspaceIds }) }
    pub fn from_archived(f_archivedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>) -> Self { Self::V5(N_22_T_WorkspaceFollowFrame_V5 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V5_f_type::V0, f_archivedSessionIds }) }
    pub fn from_pinned(f_pinnedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>) -> Self { Self::V6(N_22_T_WorkspaceFollowFrame_V6 { f_type: N_30_N_22_T_WorkspaceFollowFrame_V6_f_type::V0, f_pinnedSessionIds }) }
}
pub use crate::brands::port_types_381bc5a81bb4::T_WorkspaceId as T_WorkspaceId;
pub use crate::wire_records::port_types_381bc5a81bb4::T_SessionActivityItem as T_SessionActivityItem;
pub use crate::wire_records::port_types_160907a73cb4::T_DirectoryEntry as T_DirectoryEntry;
pub use crate::wire_records::port_types_160907a73cb4::T_DirectoryListing as T_DirectoryListing;
