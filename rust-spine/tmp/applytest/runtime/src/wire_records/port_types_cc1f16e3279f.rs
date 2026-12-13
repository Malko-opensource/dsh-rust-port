#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_18_T_InitializeParams_f_capabilities {
    #[serde(rename = "userQuestions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_userQuestions: MaybeMissing<bool>,
});
crate::named_wire_record!(T_InitializeParams {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "approvalRequests", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvalRequests: MaybeMissing<bool>,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "capabilities", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_capabilities: MaybeMissing<N_18_T_InitializeParams_f_capabilities>,
});
pub type T_SdkUserQuestionAnswer = crate::wire_records::port_types_20bd05c79d7d::T_AskUserQuestionAnswer;
crate::named_wire_record!(T_SdkUserQuestionCancelled {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(N_18_T_InitializeResult_f_serverInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::named_wire_record!(T_InitializeResult {
    #[serde(rename = "serverInfo", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serverInfo: N_18_T_InitializeResult_f_serverInfo,
});
crate::wire_choices!(N_22_T_SdkEncodedImageBlock_f_type, V0 => "image");
crate::wire_choices!(N_22_T_SdkEncodedImageBlock_f_mimeType, V0 => "image/png", V1 => "image/jpeg", V2 => "image/webp", V3 => "image/gif");
crate::named_wire_record!(T_SdkEncodedImageBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_22_T_SdkEncodedImageBlock_f_type,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "mimeType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mimeType: N_22_T_SdkEncodedImageBlock_f_mimeType,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionPromptResult {
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: WireText,
});
crate::wire_choices!(N_28_N_20_T_SessionQueryResult_V0_f_kind, V0 => "prompt");
crate::named_wire_record!(N_20_T_SessionQueryResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_SessionQueryResult_V0_f_kind,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: WireText,
});
crate::wire_choices!(N_28_N_20_T_SessionQueryResult_V1_f_kind, V0 => "command");
crate::named_wire_record!(N_20_T_SessionQueryResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_SessionQueryResult_V1_f_kind,
    #[serde(rename = "execution", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_execution: crate::wire_records::port_types_eb6a68602047::T_CommandExecution,
});
crate::tagged_wire_union!(T_SessionQueryResult, "kind",
    V0(N_20_T_SessionQueryResult_V0) => ["prompt"],
    V1(N_20_T_SessionQueryResult_V1) => ["command"],
);
impl T_SessionQueryResult {
    pub fn from_command(f_execution: crate::wire_records::port_types_eb6a68602047::T_CommandExecution) -> Self { Self::V1(N_20_T_SessionQueryResult_V1 { f_kind: N_28_N_20_T_SessionQueryResult_V1_f_kind::V0, f_execution }) }
}
crate::named_wire_record!(T_SessionResumeParams {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "permissionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_permissionMode: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionWaitParams {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(T_SessionWorkingDirectoryParams {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(T_SessionWorkingDirectorySetParams {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::named_wire_record!(T_SessionWorkingDirectoryResult {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
});
crate::wire_choices!(T_SdkRunStatus, V0 => "ok", V1 => "error");
crate::wire_choices!(N_27_T_SessionStatusNotification_f_status, V0 => "idle", V1 => "running");
crate::named_wire_record!(T_SessionStatusNotification {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_27_T_SessionStatusNotification_f_status,
});
crate::named_wire_record!(T_SubagentStartedNotification {
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: WireText,
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: WireText,
});
crate::named_wire_record!(T_ApprovalRequestParams {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "toolName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolName: WireText,
    #[serde(rename = "callId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_callId: MaybeMissing<WireText>,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::wire_choices!(N_23_T_ApprovalRequestResult_f_outcome, V0 => "allowed-once", V1 => "rejected", V2 => "cancelled");
crate::named_wire_record!(T_ApprovalRequestResult {
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: N_23_T_ApprovalRequestResult_f_outcome,
});
crate::named_wire_record!(N_28_T_HarnessSdkClientRequestMap_f_approval_request {
    #[serde(rename = "params", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_params: T_ApprovalRequestParams,
    #[serde(rename = "result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_result: T_ApprovalRequestResult,
});
crate::named_wire_record!(T_HarnessSdkClientRequestMap {
    #[serde(rename = "approval/request", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_approval_request: N_28_T_HarnessSdkClientRequestMap_f_approval_request,
});
pub use crate::wire_records::port_types_eb6a68602047::T_CommandExecution as T_CommandExecution;
