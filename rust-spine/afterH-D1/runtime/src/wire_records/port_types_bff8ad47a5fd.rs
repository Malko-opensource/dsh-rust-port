#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ModelSelection {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ModelReasoningEffort {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ModelReasoning {
    #[serde(rename = "efforts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_efforts: Vec<T_ModelReasoningEffort>,
    #[serde(rename = "defaultEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultEffort: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ModelCatalogFailure {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_21_N_13_T_QueueAction_V0_f_kind, V0 => "edit");
crate::named_wire_record!(N_13_T_QueueAction_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_QueueAction_V0_f_kind,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: Vec<crate::wire_records::port_types_bc0471a62bde::T_TextBlock>,
});
crate::wire_choices!(N_21_N_13_T_QueueAction_V1_f_kind, V0 => "remove");
crate::named_wire_record!(N_13_T_QueueAction_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_QueueAction_V1_f_kind,
});
crate::wire_choices!(N_21_N_13_T_QueueAction_V2_f_kind, V0 => "steer");
crate::named_wire_record!(N_13_T_QueueAction_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_N_13_T_QueueAction_V2_f_kind,
});
crate::tagged_wire_union!(T_QueueAction, "kind",
    V0(N_13_T_QueueAction_V0) => ["edit"],
    V1(N_13_T_QueueAction_V1) => ["remove"],
    V2(N_13_T_QueueAction_V2) => ["steer"],
);
impl T_QueueAction {
    pub fn from_edit(f_content: Vec<crate::wire_records::port_types_bc0471a62bde::T_TextBlock>) -> Self { Self::V0(N_13_T_QueueAction_V0 { f_kind: N_21_N_13_T_QueueAction_V0_f_kind::V0, f_content }) }
    pub fn from_remove() -> Self { Self::V1(N_13_T_QueueAction_V1 { f_kind: N_21_N_13_T_QueueAction_V1_f_kind::V0 }) }
    pub fn from_steer() -> Self { Self::V2(N_13_T_QueueAction_V2 { f_kind: N_21_N_13_T_QueueAction_V2_f_kind::V0 }) }
}
crate::named_wire_record!(T_SessionSearchItem {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "snippet", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_snippet: WireText,
});
crate::named_wire_record!(T_SkillListRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SkillEntry {
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "whenToUse", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_whenToUse: MaybeMissing<WireText>,
    #[serde(rename = "modelInvocable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modelInvocable: bool,
});
crate::named_wire_record!(T_SkillListValue {
    #[serde(rename = "skills", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_skills: Vec<T_SkillEntry>,
});
crate::named_wire_record!(T_SessionListRequest {
    #[serde(rename = "cursor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cursor: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionSearchRequest {
    #[serde(rename = "query", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_query: WireText,
});
crate::named_wire_record!(T_SessionSearchValue {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_SessionSearchItem>,
    #[serde(rename = "hasMore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasMore: bool,
});
crate::named_wire_record!(T_SessionCreateRequest {
    #[serde(rename = "workspaceId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_workspaceId: MaybeMissing<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionCreateValue {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionSelectModelRequest {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<WireText>,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionSelectModelValue {
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: T_ModelSelection,
});
crate::named_wire_record!(T_SessionRenameRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
crate::named_wire_record!(T_SessionRenameValue {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
});
crate::wire_choices!(N_20_T_SessionForkRequest_f_origin, V0 => "side");
crate::named_wire_record!(T_SessionForkRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "atSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_atSeq: MaybeMissing<WireNumber>,
    #[serde(rename = "allowMigration", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowMigration: MaybeMissing<bool>,
    #[serde(rename = "origin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_origin: MaybeMissing<N_20_T_SessionForkRequest_f_origin>,
});
crate::named_wire_record!(T_SessionForkValue {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionPromptValue {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: True,
});
crate::named_wire_record!(T_SessionAttachmentRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef,
});
crate::named_wire_record!(T_SessionAttachmentValue {
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::named_wire_record!(T_SessionUpdateQueueRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "itemId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_itemId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: T_QueueAction,
});
crate::named_wire_record!(T_SessionUpdateQueueValue {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: True,
});
crate::named_wire_record!(T_SessionCancelRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionCancelValue {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: True,
});
crate::wire_choices!(N_33_T_SessionOpenWorkspacePathRequest_f_action, V0 => "reveal");
crate::named_wire_record!(T_SessionOpenWorkspacePathRequest {
    #[serde(rename = "action", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_action: MaybeMissing<N_33_T_SessionOpenWorkspacePathRequest_f_action>,
    #[serde(rename = "application", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_application: MaybeMissing<WireText>,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::named_wire_record!(T_SessionOpenWorkspacePathValue {
    #[serde(rename = "opened", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_opened: True,
});
crate::wire_choices!(N_24_N_16_T_SessionAddress_V0_f_kind, V0 => "session");
crate::named_wire_record!(N_16_T_SessionAddress_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_SessionAddress_V0_f_kind,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_24_N_16_T_SessionAddress_V1_f_kind, V0 => "subagent");
crate::wire_choices!(N_24_N_16_T_SessionAddress_V1_f_mode, V0 => "one-shot", V1 => "continuable", V2 => "unknown");
crate::named_wire_record!(N_16_T_SessionAddress_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_SessionAddress_V1_f_kind,
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_24_N_16_T_SessionAddress_V1_f_mode,
});
crate::tagged_wire_union!(T_SessionAddress, "kind",
    V0(N_16_T_SessionAddress_V0) => ["session"],
    V1(N_16_T_SessionAddress_V1) => ["subagent"],
);
impl T_SessionAddress {
    pub fn from_session(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId) -> Self { Self::V0(N_16_T_SessionAddress_V0 { f_kind: N_24_N_16_T_SessionAddress_V0_f_kind::V0, f_sessionId }) }
    pub fn from_subagent(f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_mode: N_24_N_16_T_SessionAddress_V1_f_mode) -> Self { Self::V1(N_16_T_SessionAddress_V1 { f_kind: N_24_N_16_T_SessionAddress_V1_f_kind::V0, f_parentSessionId, f_childSessionId, f_mode }) }
}
crate::named_wire_record!(T_SessionProjectionsRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionWireEvent {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireNumber,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
    #[serde(rename = "ignorable", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ignorable: MaybeMissing<True>,
    #[serde(rename = "sourceEventSeqs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sourceEventSeqs: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "surfaceOp", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_surfaceOp: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::wire_choices!(N_19_T_SessionEventEntry_f_type, V0 => "event");
crate::named_wire_record!(T_SessionEventEntry {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_19_T_SessionEventEntry_f_type,
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: T_SessionWireEvent,
});
crate::named_wire_record!(T_SessionWireHeader {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "parentSession", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parentSession: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "isSeeded", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isSeeded: bool,
    #[serde(rename = "origin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_origin: MaybeMissing<crate::wire_records::port_types_22a48cfd3f08::T_SessionOrigin>,
    #[serde(rename = "delegationDepth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_delegationDepth: MaybeMissing<WireNumber>,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::wire_choices!(N_22_T_SessionWireSurfaceOp_Text, V0 => "append");
crate::wire_choices!(N_34_N_22_T_SessionWireSurfaceOp_Object_f_op, V0 => "replace");
crate::named_wire_record!(N_22_T_SessionWireSurfaceOp_Object {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_34_N_22_T_SessionWireSurfaceOp_Object_f_op,
    #[serde(rename = "startSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startSeq: WireNumber,
    #[serde(rename = "endSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endSeq: WireNumber,
});
crate::wire_shape_union!(T_SessionWireSurfaceOp, Text(N_22_T_SessionWireSurfaceOp_Text), Object(N_22_T_SessionWireSurfaceOp_Object));
pub type T_SessionHistoryRecord = T_SessionEventEntry;
crate::named_wire_record!(N_20_T_SessionPageRequest_f_turnWindow {
    #[serde(rename = "minMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minMessages: WireNumber,
    #[serde(rename = "minTurns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minTurns: WireNumber,
});
crate::named_wire_record!(T_SessionPageRequest {
    #[serde(rename = "address", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_address: T_SessionAddress,
    #[serde(rename = "throughSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_throughSeq: MaybeMissing<WireNumber>,
    #[serde(rename = "beforeSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_beforeSeq: MaybeMissing<WireNumber>,
    #[serde(rename = "maxMessages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxMessages: MaybeMissing<WireNumber>,
    #[serde(rename = "turnWindow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_turnWindow: MaybeMissing<N_20_T_SessionPageRequest_f_turnWindow>,
});
crate::named_wire_record!(N_22_T_SessionFollowRequest_f_turnWindow {
    #[serde(rename = "minMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minMessages: WireNumber,
    #[serde(rename = "minTurns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minTurns: WireNumber,
});
crate::named_wire_record!(T_SessionFollowRequest {
    #[serde(rename = "maxMessages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxMessages: MaybeMissing<WireNumber>,
    #[serde(rename = "turnWindow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_turnWindow: MaybeMissing<N_22_T_SessionFollowRequest_f_turnWindow>,
    #[serde(rename = "address", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_address: T_SessionAddress,
    #[serde(rename = "activate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activate: MaybeMissing<bool>,
    #[serde(rename = "assistantStream", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_assistantStream: MaybeMissing<True>,
});
crate::named_wire_record!(T_SessionPage {
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: Vec<T_SessionHistoryRecord>,
    #[serde(rename = "hasMore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasMore: bool,
});
pub type T_SessionProjectionValue = crate::wire_records::port_index_a7bd09005718::T_JsonValue;
crate::named_wire_record!(N_40_N_25_T_SessionProjectionUpdate_f_changes_item {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "val", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_val: T_SessionProjectionValue,
});
crate::named_wire_record!(T_SessionProjectionUpdate {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "changes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changes: Vec<N_40_N_25_T_SessionProjectionUpdate_f_changes_item>,
});
crate::wire_choices!(T_SessionPendingInput, V0 => "approval", V1 => "question", V2 => "other");
crate::named_wire_record!(T_SessionStateRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionWaitRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "afterSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_afterSeq: MaybeMissing<WireNumber>,
    #[serde(rename = "maxMessages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxMessages: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_SessionWaitOutput {
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: Vec<T_SessionHistoryRecord>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_SessionEventsPage {
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: Vec<T_SessionHistoryRecord>,
    #[serde(rename = "hasMore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasMore: bool,
    #[serde(rename = "cursor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cursor: WireNumber,
});
crate::named_wire_record!(T_SessionObserveEventRequest {
    #[serde(rename = "address", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_address: T_SessionAddress,
});
crate::wire_choices!(N_27_N_19_T_SessionEventFrame_V0_f_type, V0 => "ready");
crate::named_wire_record!(N_19_T_SessionEventFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_SessionEventFrame_V0_f_type,
});
crate::tagged_wire_union!(T_SessionEventFrame, "type",
    V0(N_19_T_SessionEventFrame_V0) => ["ready"],
    V1(T_SessionEventEntry) => ["event"],
);
impl T_SessionEventFrame {
    pub fn from_ready() -> Self { Self::V0(N_19_T_SessionEventFrame_V0 { f_type: N_27_N_19_T_SessionEventFrame_V0_f_type::V0 }) }
}
crate::wire_choices!(N_25_T_SessionProjectionChange_f_type, V0 => "projection");
crate::named_wire_record!(N_40_N_25_T_SessionProjectionChange_f_changes_item {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "val", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_val: T_SessionProjectionValue,
});
crate::named_wire_record!(T_SessionProjectionChange {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_SessionProjectionChange_f_type,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "changes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changes: Vec<N_40_N_25_T_SessionProjectionChange_f_changes_item>,
});
crate::wire_choices!(N_32_N_24_T_SessionProjectionFrame_V0_f_type, V0 => "ready");
crate::named_wire_record!(N_24_T_SessionProjectionFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_32_N_24_T_SessionProjectionFrame_V0_f_type,
});
crate::tagged_wire_union!(T_SessionProjectionFrame, "type",
    V0(N_24_T_SessionProjectionFrame_V0) => ["ready"],
    V1(T_SessionProjectionChange) => ["projection"],
);
impl T_SessionProjectionFrame {
    pub fn from_ready() -> Self { Self::V0(N_24_T_SessionProjectionFrame_V0 { f_type: N_32_N_24_T_SessionProjectionFrame_V0_f_type::V0 }) }
}
pub type T_SessionWorkspacePathApplication = crate::wire_records::port_types_9f29daa30d7e::T_NativeFileApplication;
pub use crate::wire_records::port_types_f51b93a0f430::T_SessionListMetadata as T_SessionListMetadata;
