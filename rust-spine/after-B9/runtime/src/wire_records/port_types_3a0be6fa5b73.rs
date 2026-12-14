#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_TeamId = crate::brands::port_types_3a0be6fa5b73::T_TeamId;
pub type T_TeamTaskId = crate::brands::port_types_3a0be6fa5b73::T_TeamTaskId;
pub type T_TeamMessageId = crate::brands::port_types_3a0be6fa5b73::T_TeamMessageId;
crate::wire_choices!(T_TeamMemberPhase, V0 => "provisioning", V1 => "active", V2 => "failed");
crate::wire_choices!(N_20_T_TeamMemberSnapshot_f_context, V0 => "fresh", V1 => "fork");
crate::named_wire_record!(T_TeamMemberSnapshot {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "context", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_context: N_20_T_TeamMemberSnapshot_f_context,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: T_TeamMemberPhase,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::wire_choices!(T_TeamTaskStatus, V0 => "pending", V1 => "in_progress", V2 => "completed", V3 => "deleted");
crate::named_wire_record!(T_TeamTaskSnapshot {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TeamTaskId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_TeamTaskStatus,
    #[serde(rename = "ownerId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "ownerName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerName: MaybeMissing<WireText>,
    #[serde(rename = "blockedBy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blockedBy: Vec<T_TeamTaskId>,
    #[serde(rename = "writeScopes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writeScopes: Vec<WireText>,
});
crate::named_wire_record!(T_TeamTaskView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_TeamTaskId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_TeamTaskStatus,
    #[serde(rename = "blockedBy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blockedBy: Vec<T_TeamTaskId>,
    #[serde(rename = "writeScopes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writeScopes: Vec<WireText>,
    #[serde(rename = "ownerId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "ownerName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerName: MaybeMissing<WireText>,
    #[serde(rename = "ready", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ready: bool,
    #[serde(rename = "writeScopeWarnings", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writeScopeWarnings: Vec<WireText>,
});
crate::named_wire_record!(T_TeamProjection {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
    #[serde(rename = "tasks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tasks: Vec<T_TeamTaskView>,
    #[serde(rename = "failure", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failure: MaybeMissing<WireText>,
});
crate::wire_choices!(N_19_T_TeamMessageSource_f_kind, V0 => "team-message");
crate::named_wire_record!(T_TeamMessageSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_TeamMessageSource_f_kind,
    #[serde(rename = "teamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_teamId: T_TeamId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: T_TeamMessageId,
    #[serde(rename = "senderId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_senderId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "senderName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_senderName: WireText,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "defaultEnabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultEnabled: MaybeMissing<bool>,
    #[serde(rename = "maxTasks", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTasks: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_CreateTeamTaskRequest {
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "blockedBy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_blockedBy: MaybeMissing<Vec<T_TeamTaskId>>,
    #[serde(rename = "writeScopes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_writeScopes: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(T_TeamTaskAction, V0 => "claim", V1 => "release", V2 => "edit", V3 => "set_dependencies", V4 => "complete", V5 => "reopen", V6 => "reassign", V7 => "delete");
crate::named_wire_record!(T_UpdateTeamTaskRequest {
    #[serde(rename = "taskId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_taskId: T_TeamTaskId,
    #[serde(rename = "expectedRevision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expectedRevision: WireNumber,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: T_TeamTaskAction,
    #[serde(rename = "subject", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subject: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "blockedBy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_blockedBy: MaybeMissing<Vec<T_TeamTaskId>>,
    #[serde(rename = "writeScopes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_writeScopes: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "owner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_owner: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_SessionEvent_8400ad4d3985 {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
});
crate::named_wire_record!(T_SessionEvent_fa9638042033 {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<2>,
    #[serde(rename = "teamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_teamId: T_TeamId,
    #[serde(rename = "member", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_member: T_TeamMemberSnapshot,
});
crate::named_wire_record!(T_SessionEvent_beb253062d82 {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<2>,
    #[serde(rename = "teamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_teamId: T_TeamId,
    #[serde(rename = "task", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_task: T_TeamTaskSnapshot,
});
crate::named_wire_record!(T_SessionEvent_a3220738f584 {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<2>,
    #[serde(rename = "teamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_teamId: T_TeamId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: T_TeamMessageId,
    #[serde(rename = "targetId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_SessionEventField_38c57994e5ec {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<2>,
    #[serde(rename = "teamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_teamId: T_TeamId,
    #[serde(rename = "task", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_task: T_TeamTaskSnapshot,
});

pub fn event_SessionEvent_8400ad4d3985(payload: &T_SessionEvent_8400ad4d3985) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 101, 97, 109, 47, 109, 111, 100, 101]), payload)
}

pub fn event_SessionEvent_fa9638042033(payload: &T_SessionEvent_fa9638042033) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 101, 97, 109, 47, 109, 101, 109, 98, 101, 114]), payload)
}

pub fn event_SessionEvent_beb253062d82(payload: &T_SessionEvent_beb253062d82) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 101, 97, 109, 47, 116, 97, 115, 107]), payload)
}

pub fn event_SessionEvent_a3220738f584(payload: &T_SessionEvent_a3220738f584) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 101, 97, 109, 47, 109, 101, 115, 115, 97, 103, 101, 47, 100, 101, 108, 105, 118, 101, 114, 101, 100]), payload)
}
