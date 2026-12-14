#![allow(non_camel_case_types, non_snake_case)]
use crate::wire::{WireText, WireNumber, WireObject, WireRecord, MaybeMissing};
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_TypertGatewayFaultDetails {
    #[serde(rename = "endpoint")]
    pub f_endpoint: WireText,
    #[serde(rename = "field", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_field: MaybeMissing<WireText>,
}
pub type D_gateway_ambiguous_endpoint = D_TypertGatewayFaultDetails;
pub type D_gateway_arguments_invalid = D_TypertGatewayFaultDetails;
pub type D_gateway_binding_invalid = D_TypertGatewayFaultDetails;
pub type D_gateway_context_failed = D_TypertGatewayFaultDetails;
pub type D_gateway_context_not_found = D_TypertGatewayFaultDetails;
pub type D_gateway_context_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_definition_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_input_invalid = D_TypertGatewayFaultDetails;
pub type D_gateway_interactions_forbidden = D_TypertGatewayFaultDetails;
pub type D_gateway_invocation_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_lookup_failed = D_TypertGatewayFaultDetails;
pub type D_gateway_lookup_not_found = D_TypertGatewayFaultDetails;
pub type D_gateway_lookup_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_method_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_peer_disposed = D_TypertGatewayFaultDetails;
pub type D_gateway_protocol = D_TypertGatewayFaultDetails;
pub type D_gateway_provider_mismatch = D_TypertGatewayFaultDetails;
pub type D_gateway_result_invalid = D_TypertGatewayFaultDetails;
pub type D_gateway_service_unavailable = D_TypertGatewayFaultDetails;
pub type D_gateway_signature_invalid = D_TypertGatewayFaultDetails;
pub type D_gateway_uplink_overflow = D_TypertGatewayFaultDetails;
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_job_not_found {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "jobId")]
    pub f_jobId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_RemoteAccessDeniedDetails {
    #[serde(rename = "action")]
    pub f_action: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
pub type D_remote_access_denied = D_RemoteAccessDeniedDetails;
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_observation_ended {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_wait_timeout {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_provider_credentials_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_provider_models_unavailable {
    #[serde(rename = "provider")]
    pub f_provider: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_model_unavailable {
    #[serde(rename = "provider")]
    pub f_provider: WireText,
    #[serde(rename = "model")]
    pub f_model: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_conflict {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "requestedCwd")]
    pub f_requestedCwd: WireText,
    #[serde(rename = "existingCwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_existingCwd: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_projections_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_writer_held {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_agent_busy {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_invalid_time_zone {
    #[serde(rename = "value")]
    pub f_value: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_workspace_attach_failed {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "workspaceId")]
    pub f_workspaceId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_agent_preset_conflict {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "requestedPreset")]
    pub f_requestedPreset: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_attachment_invalid {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_queue_item_not_found {
    #[serde(rename = "itemId")]
    pub f_itemId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_steer_unavailable {
    #[serde(rename = "itemId")]
    pub f_itemId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_title_invalid {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_fork_unavailable {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_migration_required {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_not_found {
    #[serde(rename = "parentSessionId")]
    pub f_parentSessionId: WireText,
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_subagent_catalog_diagnostic_f_reason {
    #[serde(rename = "corrupt")] V0,
    #[serde(rename = "unsupported")] V1,
    #[serde(rename = "unavailable")] V2,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_catalog_diagnostic {
    #[serde(rename = "parentSessionId")]
    pub f_parentSessionId: WireText,
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
    #[serde(rename = "reason")]
    pub f_reason: D_subagent_catalog_diagnostic_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_settings_rejected {
    #[serde(rename = "ns")]
    pub f_ns: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_settings_conflict {
    #[serde(rename = "ns")]
    pub f_ns: WireText,
    #[serde(rename = "expected")]
    pub f_expected: WireNumber,
    #[serde(rename = "actual")]
    pub f_actual: WireNumber,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_credential_rejected {
    #[serde(rename = "ref")]
    pub f_ref: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_terminal_view_f_issue {
    #[serde(rename = "missingTerminal")] V0,
    #[serde(rename = "inputFull")] V1,
    #[serde(rename = "attachmentEnded")] V2,
    #[serde(rename = "invalidOutput")] V3,
    #[serde(rename = "terminalLimit")] V4,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_terminal_view {
    #[serde(rename = "issue")]
    pub f_issue: D_terminal_view_f_issue,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_terminal_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_terminal_control_unavailable_f_reason {
    #[serde(rename = "read-only")] V0,
    #[serde(rename = "not-running")] V1,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_terminal_control_unavailable {
    #[serde(rename = "reason")]
    pub f_reason: D_terminal_control_unavailable_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_terminal_limit_reached {
    #[serde(rename = "limit")]
    pub f_limit: WireNumber,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_invalid_path {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_name_conflict {
    #[serde(rename = "name")]
    pub f_name: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_workspace_session_active_f_activity_item_f_kind {
    #[serde(rename = "job")] V0,
    #[serde(rename = "turn")] V1,
    #[serde(rename = "schedule")] V2,
    #[serde(rename = "subagent")] V3,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_session_active_f_activity_item_f_items_item {
    #[serde(rename = "id")]
    pub f_id: WireText,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_session_active_f_activity_item {
    #[serde(rename = "kind")]
    pub f_kind: D_workspace_session_active_f_activity_item_f_kind,
    #[serde(rename = "items", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_items: MaybeMissing<Vec<WireRecord<D_workspace_session_active_f_activity_item_f_items_item>>>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_session_active {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "activity")]
    pub f_activity: Vec<WireRecord<D_workspace_session_active_f_activity_item>>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_move_invalid {
    #[serde(rename = "workspaceId")]
    pub f_workspaceId: WireText,
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "beforeSessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_beforeSessionId: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_directory_picker_unavailable {
    #[serde(rename = "capability")]
    pub f_capability: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_directory_picker_unreadable {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_directory_picker_exists {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_directory_picker_create_failed {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_unsupported_address {
    #[serde(rename = "address")]
    pub f_address: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_unknown_workspace {
    #[serde(rename = "address")]
    pub f_address: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_search_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_watch_unsupported {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_not_found {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_outside_workspace {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_too_large {
    #[serde(rename = "path")]
    pub f_path: WireText,
    #[serde(rename = "limit")]
    pub f_limit: WireNumber,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_not_text {
    #[serde(rename = "path")]
    pub f_path: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_workspace_file_not_regular_file_f_kind {
    #[serde(rename = "directory")] V0,
    #[serde(rename = "symlink")] V1,
    #[serde(rename = "other")] V2,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_not_regular_file {
    #[serde(rename = "path")]
    pub f_path: WireText,
    #[serde(rename = "kind")]
    pub f_kind: D_workspace_file_not_regular_file_f_kind,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_workspace_file_not_directory_f_kind {
    #[serde(rename = "symlink")] V0,
    #[serde(rename = "other")] V1,
    #[serde(rename = "file")] V2,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_file_not_directory {
    #[serde(rename = "path")]
    pub f_path: WireText,
    #[serde(rename = "kind")]
    pub f_kind: D_workspace_file_not_directory_f_kind,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_manager_unknown_bundle {
    #[serde(rename = "name")]
    pub f_name: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_manager_invalid_language {
    #[serde(rename = "language")]
    pub f_language: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_plugin_manager_detail_unavailable_f_reason {
    #[serde(rename = "too-large")] V0,
    #[serde(rename = "network")] V1,
    #[serde(rename = "denied")] V2,
    #[serde(rename = "git-unavailable")] V3,
    #[serde(rename = "invalid")] V4,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_manager_detail_unavailable {
    #[serde(rename = "reason")]
    pub f_reason: D_plugin_manager_detail_unavailable_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_invalid_index_url {
    #[serde(rename = "url")]
    pub f_url: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_unknown_index {
    #[serde(rename = "url")]
    pub f_url: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_fetch_failed {
    #[serde(rename = "url")]
    pub f_url: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_invalid_index {
    #[serde(rename = "url")]
    pub f_url: WireText,
    #[serde(rename = "path")]
    pub f_path: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_invalid_query {
    #[serde(rename = "field")]
    pub f_field: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_settings_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_unknown_plugin {
    #[serde(rename = "name")]
    pub f_name: WireText,
    #[serde(rename = "version")]
    pub f_version: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_plugin_market_detail_unavailable_f_reason {
    #[serde(rename = "too-large")] V0,
    #[serde(rename = "network")] V1,
    #[serde(rename = "denied")] V2,
    #[serde(rename = "git-unavailable")] V3,
    #[serde(rename = "invalid")] V4,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plugin_market_detail_unavailable {
    #[serde(rename = "reason")]
    pub f_reason: D_plugin_market_detail_unavailable_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_pairing_read_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_remote_connection_owner_required {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_remote_connection_disposed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_remote_connection_unavailable_f_reason {
    #[serde(rename = "unreachable-host")] V0,
    #[serde(rename = "untrusted-host")] V1,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_remote_connection_unavailable {
    #[serde(rename = "reason")]
    pub f_reason: D_remote_connection_unavailable_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_remote_connection_token_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_remote_connection_url_too_long {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plan_invalid_address {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plan_not_found {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_plan_read_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_status_not_found {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_status_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_session_not_found {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_document_render_failed_f_reason {
    #[serde(rename = "unavailable")] V0,
    #[serde(rename = "input-too-large")] V1,
    #[serde(rename = "output-too-large")] V2,
    #[serde(rename = "invalid-document")] V3,
    #[serde(rename = "unsupported-format")] V4,
    #[serde(rename = "invalid-output")] V5,
    #[serde(rename = "timeout")] V6,
    #[serde(rename = "failed")] V7,
    #[serde(rename = "busy")] V8,
    #[serde(rename = "source-changed")] V9,
    #[serde(rename = "invalid-request")] V10,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_document_render_failed {
    #[serde(rename = "reason")]
    pub f_reason: D_document_render_failed_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_speech_invalid_audio {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_speech_transcription_failed_f_code {
    #[serde(rename = "timeout")] V0,
    #[serde(rename = "sign-in-required")] V1,
    #[serde(rename = "api-key-invalid")] V2,
    #[serde(rename = "rate-limited")] V3,
    #[serde(rename = "quota-exceeded")] V4,
    #[serde(rename = "service-unavailable")] V5,
    #[serde(rename = "invalid-audio")] V6,
    #[serde(rename = "service-error")] V7,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_speech_transcription_failed {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<D_speech_transcription_failed_f_code>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_connectors_conflict {
    #[serde(rename = "server")]
    pub f_server: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_connectors_refused {
    #[serde(rename = "server")]
    pub f_server: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_cotTranslation_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_unrecognized_url {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_session_started {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_worktrees_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_invalid_branch {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_invalid_name {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_branch_exists {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_no_worktree {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_session_busy {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_not_waiting {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_restore_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_not_bound {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_stale_head {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_action_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_action_unknown {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_not_a_checkout {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_no_fork_point {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_base_missing {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_head_missing {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_no_working_tree {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_filter_config_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_diff_too_large {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_checks_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_diff_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_commits_missing {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_commits_not_linear {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_local_stale {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_local_path_replaced {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_viewed_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_reviewers_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_description_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_activity_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_review_unsupported {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_review_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_lens_missing {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_lens_stale {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_forgePanel_lens_failed {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_office_document_expired {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_office_frame_retry_f_reason {
    #[serde(rename = "stale")] V0,
    #[serde(rename = "credit-timeout")] V1,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_office_frame_retry {
    #[serde(rename = "reason")]
    pub f_reason: D_office_frame_retry_f_reason,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_deepseekChatImport_owner_only {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_share_not_found {
    #[serde(rename = "shareId")]
    pub f_shareId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_share_expired {
    #[serde(rename = "shareId")]
    pub f_shareId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_missing_share_id {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_missing_session_ids {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_workspace_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_session_workspace_unknown {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_session_workspace_mismatch {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "workspaceId")]
    pub f_workspaceId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_missing_session_id {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_missing_permission {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_access_mode {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_ttl {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_allows_fork {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_session_mode {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_capabilities {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_relay {
    #[serde(rename = "relay")]
    pub f_relay: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_invalid_relay_url {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_relay_url_required {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_liveshareShares_owner_login_required_f_identity_f_state {
    #[serde(rename = "verified")] V0,
    #[serde(rename = "expired")] V1,
    #[serde(rename = "unverified")] V2,
    #[serde(rename = "relay-unsupported")] V3,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_owner_login_required_f_identity_f_claim {
    #[serde(rename = "claimed")]
    pub f_claimed: WireNumber,
    #[serde(rename = "skipped")]
    pub f_skipped: WireNumber,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_owner_login_required_f_identity {
    #[serde(rename = "state")]
    pub f_state: D_liveshareShares_owner_login_required_f_identity_f_state,
    #[serde(rename = "relay")]
    pub f_relay: WireText,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "subjectId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subjectId: MaybeMissing<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "renewed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_renewed: MaybeMissing<bool>,
    #[serde(rename = "claim", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_claim: MaybeMissing<WireRecord<D_liveshareShares_owner_login_required_f_identity_f_claim>>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_owner_login_required {
    #[serde(rename = "identity")]
    pub f_identity: WireRecord<D_liveshareShares_owner_login_required_f_identity>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_liveshareShares_relay_upgrade_required_f_identity_f_state {
    #[serde(rename = "verified")] V0,
    #[serde(rename = "expired")] V1,
    #[serde(rename = "unverified")] V2,
    #[serde(rename = "relay-unsupported")] V3,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_relay_upgrade_required_f_identity_f_claim {
    #[serde(rename = "claimed")]
    pub f_claimed: WireNumber,
    #[serde(rename = "skipped")]
    pub f_skipped: WireNumber,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_relay_upgrade_required_f_identity {
    #[serde(rename = "state")]
    pub f_state: D_liveshareShares_relay_upgrade_required_f_identity_f_state,
    #[serde(rename = "relay")]
    pub f_relay: WireText,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "subjectId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subjectId: MaybeMissing<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "renewed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_renewed: MaybeMissing<bool>,
    #[serde(rename = "claim", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_claim: MaybeMissing<WireRecord<D_liveshareShares_relay_upgrade_required_f_identity_f_claim>>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_relay_upgrade_required {
    #[serde(rename = "identity")]
    pub f_identity: WireRecord<D_liveshareShares_relay_upgrade_required_f_identity>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_relay_unavailable {
    #[serde(rename = "relay")]
    pub f_relay: WireText,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_owner_state_unavailable {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_owner_state_held {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_unknown_plugin {
    #[serde(rename = "plugin")]
    pub f_plugin: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_endpoint_not_offered {
    #[serde(rename = "plugin")]
    pub f_plugin: WireText,
    #[serde(rename = "endpoint")]
    pub f_endpoint: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_liveshareShares_audit_unavailable {
    #[serde(rename = "relay")]
    pub f_relay: WireText,
    #[serde(rename = "status", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_status: MaybeMissing<WireNumber>,
    #[serde(rename = "contentType", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contentType: MaybeMissing<WireText>,
    #[serde(rename = "body", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_body: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_readAloud_message_not_found {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_readAloud_stale_plan {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_readAloud_synthesis_failed_f_code {
    #[serde(rename = "timeout")] V0,
    #[serde(rename = "sign-in-required")] V1,
    #[serde(rename = "api-key-invalid")] V2,
    #[serde(rename = "rate-limited")] V3,
    #[serde(rename = "quota-exceeded")] V4,
    #[serde(rename = "service-unavailable")] V5,
    #[serde(rename = "service-error")] V6,
    #[serde(rename = "text-rejected")] V7,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_readAloud_synthesis_failed {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<D_readAloud_synthesis_failed_f_code>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_llm_model_discovery_rejected {
    #[serde(rename = "settingsNs")]
    pub f_settingsNs: WireText,
    #[serde(rename = "baseURL", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseURL: MaybeMissing<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_agent_preset_no_default {
    #[serde(rename = "available")]
    pub f_available: Vec<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_agent_preset_not_found {
    #[serde(rename = "agentPreset")]
    pub f_agentPreset: WireText,
    #[serde(rename = "available")]
    pub f_available: Vec<WireText>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_agent_preset_invalid {
    #[serde(rename = "agentPreset")]
    pub f_agentPreset: WireText,
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_agent_preset_locked {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
    #[serde(rename = "agentPreset")]
    pub f_agentPreset: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum D_schedule_input_invalid_f_code {
    #[serde(rename = "invalid_prompt")] V0,
    #[serde(rename = "invalid_selector")] V1,
    #[serde(rename = "invalid_rule")] V2,
    #[serde(rename = "invalid_time_zone")] V3,
    #[serde(rename = "not_future")] V4,
    #[serde(rename = "time_out_of_range")] V5,
    #[serde(rename = "frequency_too_high")] V6,
    #[serde(rename = "subagent_session")] V7,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_schedule_input_invalid {
    #[serde(rename = "code")]
    pub f_code: D_schedule_input_invalid_f_code,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_schedule_target_archived {
    #[serde(rename = "sessionId")]
    pub f_sessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_invalid_time_zone {
    #[serde(rename = "value")]
    pub f_value: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_not_resumable {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_unauthorized {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_attachment_invalid {
    #[serde(rename = "reason")]
    pub f_reason: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_delivery_unavailable {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_model_unavailable {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_model_selection_unavailable {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_subagent_model_selection_unconfirmed {
    #[serde(rename = "childSessionId")]
    pub f_childSessionId: WireText,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_gateway_bad_request {
    #[serde(rename = "issues", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_issues: MaybeMissing<Vec<WireObject>>,
}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_gateway_cancelled {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_gateway_internal {

}
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct D_workspace_not_found {
    #[serde(rename = "workspaceId")]
    pub f_workspaceId: WireText,
}
#[derive(Debug, serde::Serialize)]
#[serde(tag = "code", content = "details")]
pub enum RemoteDetails {
    #[serde(rename = "gateway/ambiguous-endpoint")] gateway_ambiguous_endpoint(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/arguments-invalid")] gateway_arguments_invalid(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/binding-invalid")] gateway_binding_invalid(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/context-failed")] gateway_context_failed(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/context-not-found")] gateway_context_not_found(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/context-unavailable")] gateway_context_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/definition-unavailable")] gateway_definition_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/input-invalid")] gateway_input_invalid(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/interactions-forbidden")] gateway_interactions_forbidden(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/invocation-unavailable")] gateway_invocation_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/lookup-failed")] gateway_lookup_failed(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/lookup-not-found")] gateway_lookup_not_found(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/lookup-unavailable")] gateway_lookup_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/method-unavailable")] gateway_method_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/peer-disposed")] gateway_peer_disposed(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/protocol")] gateway_protocol(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/provider-mismatch")] gateway_provider_mismatch(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/result-invalid")] gateway_result_invalid(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/service-unavailable")] gateway_service_unavailable(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/signature-invalid")] gateway_signature_invalid(D_TypertGatewayFaultDetails),
    #[serde(rename = "gateway/uplink-overflow")] gateway_uplink_overflow(D_TypertGatewayFaultDetails),
    #[serde(rename = "job/not-found")] job_not_found(D_job_not_found),
    #[serde(rename = "remote-access/denied")] remote_access_denied(D_RemoteAccessDeniedDetails),
    #[serde(rename = "session/observation-ended")] session_observation_ended(D_session_observation_ended),
    #[serde(rename = "session/wait-timeout")] session_wait_timeout(D_session_wait_timeout),
    #[serde(rename = "session/provider-credentials-unavailable")] session_provider_credentials_unavailable(D_session_provider_credentials_unavailable),
    #[serde(rename = "session/provider-models-unavailable")] session_provider_models_unavailable(D_session_provider_models_unavailable),
    #[serde(rename = "session/model-unavailable")] session_model_unavailable(D_session_model_unavailable),
    #[serde(rename = "session/conflict")] session_conflict(D_session_conflict),
    #[serde(rename = "session/projections-unavailable")] session_projections_unavailable(D_session_projections_unavailable),
    #[serde(rename = "session/writer-held")] session_writer_held(D_session_writer_held),
    #[serde(rename = "session/agent-busy")] session_agent_busy(D_session_agent_busy),
    #[serde(rename = "session/invalid-time-zone")] session_invalid_time_zone(D_session_invalid_time_zone),
    #[serde(rename = "session/workspace-attach-failed")] session_workspace_attach_failed(D_session_workspace_attach_failed),
    #[serde(rename = "agent-preset/conflict")] agent_preset_conflict(D_agent_preset_conflict),
    #[serde(rename = "session/attachment-invalid")] session_attachment_invalid(D_session_attachment_invalid),
    #[serde(rename = "session/queue-item-not-found")] session_queue_item_not_found(D_session_queue_item_not_found),
    #[serde(rename = "session/steer-unavailable")] session_steer_unavailable(D_session_steer_unavailable),
    #[serde(rename = "session/title-invalid")] session_title_invalid(D_session_title_invalid),
    #[serde(rename = "session/fork-unavailable")] session_fork_unavailable(D_session_fork_unavailable),
    #[serde(rename = "session/migration-required")] session_migration_required(D_session_migration_required),
    #[serde(rename = "subagent/not-found")] subagent_not_found(D_subagent_not_found),
    #[serde(rename = "subagent/catalog-diagnostic")] subagent_catalog_diagnostic(D_subagent_catalog_diagnostic),
    #[serde(rename = "settings/rejected")] settings_rejected(D_settings_rejected),
    #[serde(rename = "settings/conflict")] settings_conflict(D_settings_conflict),
    #[serde(rename = "credential/rejected")] credential_rejected(D_credential_rejected),
    #[serde(rename = "terminal/view")] terminal_view(D_terminal_view),
    #[serde(rename = "terminal/unavailable")] terminal_unavailable(D_terminal_unavailable),
    #[serde(rename = "terminal/control-unavailable")] terminal_control_unavailable(D_terminal_control_unavailable),
    #[serde(rename = "terminal/limit-reached")] terminal_limit_reached(D_terminal_limit_reached),
    #[serde(rename = "workspace/invalid-path")] workspace_invalid_path(D_workspace_invalid_path),
    #[serde(rename = "workspace/name-conflict")] workspace_name_conflict(D_workspace_name_conflict),
    #[serde(rename = "workspace/session-active")] workspace_session_active(D_workspace_session_active),
    #[serde(rename = "workspace/move-invalid")] workspace_move_invalid(D_workspace_move_invalid),
    #[serde(rename = "directory-picker/unavailable")] directory_picker_unavailable(D_directory_picker_unavailable),
    #[serde(rename = "directory-picker/unreadable")] directory_picker_unreadable(D_directory_picker_unreadable),
    #[serde(rename = "directory-picker/exists")] directory_picker_exists(D_directory_picker_exists),
    #[serde(rename = "directory-picker/create-failed")] directory_picker_create_failed(D_directory_picker_create_failed),
    #[serde(rename = "workspace-file/unsupported-address")] workspace_file_unsupported_address(D_workspace_file_unsupported_address),
    #[serde(rename = "workspace-file/unknown-workspace")] workspace_file_unknown_workspace(D_workspace_file_unknown_workspace),
    #[serde(rename = "workspace-file/search-failed")] workspace_file_search_failed(D_workspace_file_search_failed),
    #[serde(rename = "workspace-file/watch-unsupported")] workspace_file_watch_unsupported(D_workspace_file_watch_unsupported),
    #[serde(rename = "workspace-file/not-found")] workspace_file_not_found(D_workspace_file_not_found),
    #[serde(rename = "workspace-file/outside-workspace")] workspace_file_outside_workspace(D_workspace_file_outside_workspace),
    #[serde(rename = "workspace-file/too-large")] workspace_file_too_large(D_workspace_file_too_large),
    #[serde(rename = "workspace-file/not-text")] workspace_file_not_text(D_workspace_file_not_text),
    #[serde(rename = "workspace-file/not-regular-file")] workspace_file_not_regular_file(D_workspace_file_not_regular_file),
    #[serde(rename = "workspace-file/not-directory")] workspace_file_not_directory(D_workspace_file_not_directory),
    #[serde(rename = "plugin-manager/unknown-bundle")] plugin_manager_unknown_bundle(D_plugin_manager_unknown_bundle),
    #[serde(rename = "plugin-manager/invalid-language")] plugin_manager_invalid_language(D_plugin_manager_invalid_language),
    #[serde(rename = "plugin-manager/detail-unavailable")] plugin_manager_detail_unavailable(D_plugin_manager_detail_unavailable),
    #[serde(rename = "plugin-market/invalid-index-url")] plugin_market_invalid_index_url(D_plugin_market_invalid_index_url),
    #[serde(rename = "plugin-market/unknown-index")] plugin_market_unknown_index(D_plugin_market_unknown_index),
    #[serde(rename = "plugin-market/fetch-failed")] plugin_market_fetch_failed(D_plugin_market_fetch_failed),
    #[serde(rename = "plugin-market/invalid-index")] plugin_market_invalid_index(D_plugin_market_invalid_index),
    #[serde(rename = "plugin-market/invalid-query")] plugin_market_invalid_query(D_plugin_market_invalid_query),
    #[serde(rename = "plugin-market/settings-unavailable")] plugin_market_settings_unavailable(D_plugin_market_settings_unavailable),
    #[serde(rename = "plugin-market/unknown-plugin")] plugin_market_unknown_plugin(D_plugin_market_unknown_plugin),
    #[serde(rename = "plugin-market/detail-unavailable")] plugin_market_detail_unavailable(D_plugin_market_detail_unavailable),
    #[serde(rename = "pairing/read-failed")] pairing_read_failed(D_pairing_read_failed),
    #[serde(rename = "remote-connection/owner-required")] remote_connection_owner_required(D_remote_connection_owner_required),
    #[serde(rename = "remote-connection/disposed")] remote_connection_disposed(D_remote_connection_disposed),
    #[serde(rename = "remote-connection/unavailable")] remote_connection_unavailable(D_remote_connection_unavailable),
    #[serde(rename = "remote-connection/token-unavailable")] remote_connection_token_unavailable(D_remote_connection_token_unavailable),
    #[serde(rename = "remote-connection/url-too-long")] remote_connection_url_too_long(D_remote_connection_url_too_long),
    #[serde(rename = "plan/invalid-address")] plan_invalid_address(D_plan_invalid_address),
    #[serde(rename = "plan/not-found")] plan_not_found(D_plan_not_found),
    #[serde(rename = "plan/read-failed")] plan_read_failed(D_plan_read_failed),
    #[serde(rename = "session-status/not-found")] session_status_not_found(D_session_status_not_found),
    #[serde(rename = "session-status/unavailable")] session_status_unavailable(D_session_status_unavailable),
    #[serde(rename = "session/not-found")] session_not_found(D_session_not_found),
    #[serde(rename = "document-render/failed")] document_render_failed(D_document_render_failed),
    #[serde(rename = "speech/invalid-audio")] speech_invalid_audio(D_speech_invalid_audio),
    #[serde(rename = "speech/transcription-failed")] speech_transcription_failed(D_speech_transcription_failed),
    #[serde(rename = "connectors/conflict")] connectors_conflict(D_connectors_conflict),
    #[serde(rename = "connectors/refused")] connectors_refused(D_connectors_refused),
    #[serde(rename = "cotTranslation/failed")] cotTranslation_failed(D_cotTranslation_failed),
    #[serde(rename = "forgePanel/unrecognized-url")] forgePanel_unrecognized_url(D_forgePanel_unrecognized_url),
    #[serde(rename = "forgePanel/session-started")] forgePanel_session_started(D_forgePanel_session_started),
    #[serde(rename = "forgePanel/worktrees-unavailable")] forgePanel_worktrees_unavailable(D_forgePanel_worktrees_unavailable),
    #[serde(rename = "forgePanel/invalid-branch")] forgePanel_invalid_branch(D_forgePanel_invalid_branch),
    #[serde(rename = "forgePanel/invalid-name")] forgePanel_invalid_name(D_forgePanel_invalid_name),
    #[serde(rename = "forgePanel/branch-exists")] forgePanel_branch_exists(D_forgePanel_branch_exists),
    #[serde(rename = "forgePanel/no-worktree")] forgePanel_no_worktree(D_forgePanel_no_worktree),
    #[serde(rename = "forgePanel/session-busy")] forgePanel_session_busy(D_forgePanel_session_busy),
    #[serde(rename = "forgePanel/not-waiting")] forgePanel_not_waiting(D_forgePanel_not_waiting),
    #[serde(rename = "forgePanel/restore-failed")] forgePanel_restore_failed(D_forgePanel_restore_failed),
    #[serde(rename = "forgePanel/not-bound")] forgePanel_not_bound(D_forgePanel_not_bound),
    #[serde(rename = "forgePanel/stale-head")] forgePanel_stale_head(D_forgePanel_stale_head),
    #[serde(rename = "forgePanel/action-failed")] forgePanel_action_failed(D_forgePanel_action_failed),
    #[serde(rename = "forgePanel/action-unknown")] forgePanel_action_unknown(D_forgePanel_action_unknown),
    #[serde(rename = "forgePanel/not-a-checkout")] forgePanel_not_a_checkout(D_forgePanel_not_a_checkout),
    #[serde(rename = "forgePanel/no-fork-point")] forgePanel_no_fork_point(D_forgePanel_no_fork_point),
    #[serde(rename = "forgePanel/base-missing")] forgePanel_base_missing(D_forgePanel_base_missing),
    #[serde(rename = "forgePanel/head-missing")] forgePanel_head_missing(D_forgePanel_head_missing),
    #[serde(rename = "forgePanel/no-working-tree")] forgePanel_no_working_tree(D_forgePanel_no_working_tree),
    #[serde(rename = "forgePanel/filter-config-failed")] forgePanel_filter_config_failed(D_forgePanel_filter_config_failed),
    #[serde(rename = "forgePanel/diff-too-large")] forgePanel_diff_too_large(D_forgePanel_diff_too_large),
    #[serde(rename = "forgePanel/checks-failed")] forgePanel_checks_failed(D_forgePanel_checks_failed),
    #[serde(rename = "forgePanel/diff-failed")] forgePanel_diff_failed(D_forgePanel_diff_failed),
    #[serde(rename = "forgePanel/commits-missing")] forgePanel_commits_missing(D_forgePanel_commits_missing),
    #[serde(rename = "forgePanel/commits-not-linear")] forgePanel_commits_not_linear(D_forgePanel_commits_not_linear),
    #[serde(rename = "forgePanel/local-stale")] forgePanel_local_stale(D_forgePanel_local_stale),
    #[serde(rename = "forgePanel/local-path-replaced")] forgePanel_local_path_replaced(D_forgePanel_local_path_replaced),
    #[serde(rename = "forgePanel/viewed-failed")] forgePanel_viewed_failed(D_forgePanel_viewed_failed),
    #[serde(rename = "forgePanel/reviewers-failed")] forgePanel_reviewers_failed(D_forgePanel_reviewers_failed),
    #[serde(rename = "forgePanel/description-failed")] forgePanel_description_failed(D_forgePanel_description_failed),
    #[serde(rename = "forgePanel/activity-failed")] forgePanel_activity_failed(D_forgePanel_activity_failed),
    #[serde(rename = "forgePanel/review-unsupported")] forgePanel_review_unsupported(D_forgePanel_review_unsupported),
    #[serde(rename = "forgePanel/review-failed")] forgePanel_review_failed(D_forgePanel_review_failed),
    #[serde(rename = "forgePanel/lens-missing")] forgePanel_lens_missing(D_forgePanel_lens_missing),
    #[serde(rename = "forgePanel/lens-stale")] forgePanel_lens_stale(D_forgePanel_lens_stale),
    #[serde(rename = "forgePanel/lens-failed")] forgePanel_lens_failed(D_forgePanel_lens_failed),
    #[serde(rename = "office/document-expired")] office_document_expired(D_office_document_expired),
    #[serde(rename = "office/frame-retry")] office_frame_retry(D_office_frame_retry),
    #[serde(rename = "deepseekChatImport/owner-only")] deepseekChatImport_owner_only(D_deepseekChatImport_owner_only),
    #[serde(rename = "liveshareShares/share-not-found")] liveshareShares_share_not_found(D_liveshareShares_share_not_found),
    #[serde(rename = "liveshareShares/share-expired")] liveshareShares_share_expired(D_liveshareShares_share_expired),
    #[serde(rename = "liveshareShares/missing-share-id")] liveshareShares_missing_share_id(D_liveshareShares_missing_share_id),
    #[serde(rename = "liveshareShares/missing-session-ids")] liveshareShares_missing_session_ids(D_liveshareShares_missing_session_ids),
    #[serde(rename = "liveshareShares/workspace-unavailable")] liveshareShares_workspace_unavailable(D_liveshareShares_workspace_unavailable),
    #[serde(rename = "liveshareShares/session-workspace-unknown")] liveshareShares_session_workspace_unknown(D_liveshareShares_session_workspace_unknown),
    #[serde(rename = "liveshareShares/session-workspace-mismatch")] liveshareShares_session_workspace_mismatch(D_liveshareShares_session_workspace_mismatch),
    #[serde(rename = "liveshareShares/missing-session-id")] liveshareShares_missing_session_id(D_liveshareShares_missing_session_id),
    #[serde(rename = "liveshareShares/missing-permission")] liveshareShares_missing_permission(D_liveshareShares_missing_permission),
    #[serde(rename = "liveshareShares/invalid-access-mode")] liveshareShares_invalid_access_mode(D_liveshareShares_invalid_access_mode),
    #[serde(rename = "liveshareShares/invalid-ttl")] liveshareShares_invalid_ttl(D_liveshareShares_invalid_ttl),
    #[serde(rename = "liveshareShares/invalid-allows-fork")] liveshareShares_invalid_allows_fork(D_liveshareShares_invalid_allows_fork),
    #[serde(rename = "liveshareShares/invalid-session-mode")] liveshareShares_invalid_session_mode(D_liveshareShares_invalid_session_mode),
    #[serde(rename = "liveshareShares/invalid-capabilities")] liveshareShares_invalid_capabilities(D_liveshareShares_invalid_capabilities),
    #[serde(rename = "liveshareShares/invalid-relay")] liveshareShares_invalid_relay(D_liveshareShares_invalid_relay),
    #[serde(rename = "liveshareShares/invalid-relay-url")] liveshareShares_invalid_relay_url(D_liveshareShares_invalid_relay_url),
    #[serde(rename = "liveshareShares/relay-url-required")] liveshareShares_relay_url_required(D_liveshareShares_relay_url_required),
    #[serde(rename = "liveshareShares/owner-login-required")] liveshareShares_owner_login_required(D_liveshareShares_owner_login_required),
    #[serde(rename = "liveshareShares/relay-upgrade-required")] liveshareShares_relay_upgrade_required(D_liveshareShares_relay_upgrade_required),
    #[serde(rename = "liveshareShares/relay-unavailable")] liveshareShares_relay_unavailable(D_liveshareShares_relay_unavailable),
    #[serde(rename = "liveshareShares/owner-state-unavailable")] liveshareShares_owner_state_unavailable(D_liveshareShares_owner_state_unavailable),
    #[serde(rename = "liveshareShares/owner-state-held")] liveshareShares_owner_state_held(D_liveshareShares_owner_state_held),
    #[serde(rename = "liveshareShares/unknown-plugin")] liveshareShares_unknown_plugin(D_liveshareShares_unknown_plugin),
    #[serde(rename = "liveshareShares/endpoint-not-offered")] liveshareShares_endpoint_not_offered(D_liveshareShares_endpoint_not_offered),
    #[serde(rename = "liveshareShares/audit-unavailable")] liveshareShares_audit_unavailable(D_liveshareShares_audit_unavailable),
    #[serde(rename = "readAloud/message-not-found")] readAloud_message_not_found(D_readAloud_message_not_found),
    #[serde(rename = "readAloud/stale-plan")] readAloud_stale_plan(D_readAloud_stale_plan),
    #[serde(rename = "readAloud/synthesis-failed")] readAloud_synthesis_failed(D_readAloud_synthesis_failed),
    #[serde(rename = "llm/model-discovery-rejected")] llm_model_discovery_rejected(D_llm_model_discovery_rejected),
    #[serde(rename = "agent-preset/no-default")] agent_preset_no_default(D_agent_preset_no_default),
    #[serde(rename = "agent-preset/not-found")] agent_preset_not_found(D_agent_preset_not_found),
    #[serde(rename = "agent-preset/invalid")] agent_preset_invalid(D_agent_preset_invalid),
    #[serde(rename = "agent-preset/locked")] agent_preset_locked(D_agent_preset_locked),
    #[serde(rename = "schedule/input-invalid")] schedule_input_invalid(D_schedule_input_invalid),
    #[serde(rename = "schedule/target-archived")] schedule_target_archived(D_schedule_target_archived),
    #[serde(rename = "subagent/invalid-time-zone")] subagent_invalid_time_zone(D_subagent_invalid_time_zone),
    #[serde(rename = "subagent/not-resumable")] subagent_not_resumable(D_subagent_not_resumable),
    #[serde(rename = "subagent/unauthorized")] subagent_unauthorized(D_subagent_unauthorized),
    #[serde(rename = "subagent/attachment-invalid")] subagent_attachment_invalid(D_subagent_attachment_invalid),
    #[serde(rename = "subagent/delivery-unavailable")] subagent_delivery_unavailable(D_subagent_delivery_unavailable),
    #[serde(rename = "subagent/model-unavailable")] subagent_model_unavailable(D_subagent_model_unavailable),
    #[serde(rename = "subagent/model-selection-unavailable")] subagent_model_selection_unavailable(D_subagent_model_selection_unavailable),
    #[serde(rename = "subagent/model-selection-unconfirmed")] subagent_model_selection_unconfirmed(D_subagent_model_selection_unconfirmed),
    #[serde(rename = "gateway/bad-request")] gateway_bad_request(D_gateway_bad_request),
    #[serde(rename = "gateway/cancelled")] gateway_cancelled(D_gateway_cancelled),
    #[serde(rename = "gateway/internal")] gateway_internal(D_gateway_internal),
    #[serde(rename = "workspace/not-found")] workspace_not_found(D_workspace_not_found),
}
impl RemoteDetails {
    pub fn decode(code: &str, raw: &serde_json::value::RawValue) -> serde_json::Result<Option<Self>> {
        match code {
            "gateway/ambiguous-endpoint" => Ok(Some(Self::gateway_ambiguous_endpoint(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/arguments-invalid" => Ok(Some(Self::gateway_arguments_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/binding-invalid" => Ok(Some(Self::gateway_binding_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/context-failed" => Ok(Some(Self::gateway_context_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/context-not-found" => Ok(Some(Self::gateway_context_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/context-unavailable" => Ok(Some(Self::gateway_context_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/definition-unavailable" => Ok(Some(Self::gateway_definition_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/input-invalid" => Ok(Some(Self::gateway_input_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/interactions-forbidden" => Ok(Some(Self::gateway_interactions_forbidden(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/invocation-unavailable" => Ok(Some(Self::gateway_invocation_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/lookup-failed" => Ok(Some(Self::gateway_lookup_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/lookup-not-found" => Ok(Some(Self::gateway_lookup_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/lookup-unavailable" => Ok(Some(Self::gateway_lookup_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/method-unavailable" => Ok(Some(Self::gateway_method_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/peer-disposed" => Ok(Some(Self::gateway_peer_disposed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/protocol" => Ok(Some(Self::gateway_protocol(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/provider-mismatch" => Ok(Some(Self::gateway_provider_mismatch(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/result-invalid" => Ok(Some(Self::gateway_result_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/service-unavailable" => Ok(Some(Self::gateway_service_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/signature-invalid" => Ok(Some(Self::gateway_signature_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/uplink-overflow" => Ok(Some(Self::gateway_uplink_overflow(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "job/not-found" => Ok(Some(Self::job_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-access/denied" => Ok(Some(Self::remote_access_denied(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/observation-ended" => Ok(Some(Self::session_observation_ended(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/wait-timeout" => Ok(Some(Self::session_wait_timeout(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/provider-credentials-unavailable" => Ok(Some(Self::session_provider_credentials_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/provider-models-unavailable" => Ok(Some(Self::session_provider_models_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/model-unavailable" => Ok(Some(Self::session_model_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/conflict" => Ok(Some(Self::session_conflict(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/projections-unavailable" => Ok(Some(Self::session_projections_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/writer-held" => Ok(Some(Self::session_writer_held(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/agent-busy" => Ok(Some(Self::session_agent_busy(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/invalid-time-zone" => Ok(Some(Self::session_invalid_time_zone(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/workspace-attach-failed" => Ok(Some(Self::session_workspace_attach_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "agent-preset/conflict" => Ok(Some(Self::agent_preset_conflict(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/attachment-invalid" => Ok(Some(Self::session_attachment_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/queue-item-not-found" => Ok(Some(Self::session_queue_item_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/steer-unavailable" => Ok(Some(Self::session_steer_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/title-invalid" => Ok(Some(Self::session_title_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/fork-unavailable" => Ok(Some(Self::session_fork_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/migration-required" => Ok(Some(Self::session_migration_required(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/not-found" => Ok(Some(Self::subagent_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/catalog-diagnostic" => Ok(Some(Self::subagent_catalog_diagnostic(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "settings/rejected" => Ok(Some(Self::settings_rejected(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "settings/conflict" => Ok(Some(Self::settings_conflict(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "credential/rejected" => Ok(Some(Self::credential_rejected(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "terminal/view" => Ok(Some(Self::terminal_view(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "terminal/unavailable" => Ok(Some(Self::terminal_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "terminal/control-unavailable" => Ok(Some(Self::terminal_control_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "terminal/limit-reached" => Ok(Some(Self::terminal_limit_reached(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace/invalid-path" => Ok(Some(Self::workspace_invalid_path(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace/name-conflict" => Ok(Some(Self::workspace_name_conflict(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace/session-active" => Ok(Some(Self::workspace_session_active(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace/move-invalid" => Ok(Some(Self::workspace_move_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "directory-picker/unavailable" => Ok(Some(Self::directory_picker_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "directory-picker/unreadable" => Ok(Some(Self::directory_picker_unreadable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "directory-picker/exists" => Ok(Some(Self::directory_picker_exists(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "directory-picker/create-failed" => Ok(Some(Self::directory_picker_create_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/unsupported-address" => Ok(Some(Self::workspace_file_unsupported_address(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/unknown-workspace" => Ok(Some(Self::workspace_file_unknown_workspace(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/search-failed" => Ok(Some(Self::workspace_file_search_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/watch-unsupported" => Ok(Some(Self::workspace_file_watch_unsupported(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/not-found" => Ok(Some(Self::workspace_file_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/outside-workspace" => Ok(Some(Self::workspace_file_outside_workspace(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/too-large" => Ok(Some(Self::workspace_file_too_large(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/not-text" => Ok(Some(Self::workspace_file_not_text(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/not-regular-file" => Ok(Some(Self::workspace_file_not_regular_file(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace-file/not-directory" => Ok(Some(Self::workspace_file_not_directory(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-manager/unknown-bundle" => Ok(Some(Self::plugin_manager_unknown_bundle(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-manager/invalid-language" => Ok(Some(Self::plugin_manager_invalid_language(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-manager/detail-unavailable" => Ok(Some(Self::plugin_manager_detail_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/invalid-index-url" => Ok(Some(Self::plugin_market_invalid_index_url(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/unknown-index" => Ok(Some(Self::plugin_market_unknown_index(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/fetch-failed" => Ok(Some(Self::plugin_market_fetch_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/invalid-index" => Ok(Some(Self::plugin_market_invalid_index(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/invalid-query" => Ok(Some(Self::plugin_market_invalid_query(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/settings-unavailable" => Ok(Some(Self::plugin_market_settings_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/unknown-plugin" => Ok(Some(Self::plugin_market_unknown_plugin(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plugin-market/detail-unavailable" => Ok(Some(Self::plugin_market_detail_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "pairing/read-failed" => Ok(Some(Self::pairing_read_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-connection/owner-required" => Ok(Some(Self::remote_connection_owner_required(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-connection/disposed" => Ok(Some(Self::remote_connection_disposed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-connection/unavailable" => Ok(Some(Self::remote_connection_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-connection/token-unavailable" => Ok(Some(Self::remote_connection_token_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "remote-connection/url-too-long" => Ok(Some(Self::remote_connection_url_too_long(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plan/invalid-address" => Ok(Some(Self::plan_invalid_address(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plan/not-found" => Ok(Some(Self::plan_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "plan/read-failed" => Ok(Some(Self::plan_read_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session-status/not-found" => Ok(Some(Self::session_status_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session-status/unavailable" => Ok(Some(Self::session_status_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "session/not-found" => Ok(Some(Self::session_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "document-render/failed" => Ok(Some(Self::document_render_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "speech/invalid-audio" => Ok(Some(Self::speech_invalid_audio(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "speech/transcription-failed" => Ok(Some(Self::speech_transcription_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "connectors/conflict" => Ok(Some(Self::connectors_conflict(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "connectors/refused" => Ok(Some(Self::connectors_refused(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "cotTranslation/failed" => Ok(Some(Self::cotTranslation_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/unrecognized-url" => Ok(Some(Self::forgePanel_unrecognized_url(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/session-started" => Ok(Some(Self::forgePanel_session_started(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/worktrees-unavailable" => Ok(Some(Self::forgePanel_worktrees_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/invalid-branch" => Ok(Some(Self::forgePanel_invalid_branch(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/invalid-name" => Ok(Some(Self::forgePanel_invalid_name(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/branch-exists" => Ok(Some(Self::forgePanel_branch_exists(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/no-worktree" => Ok(Some(Self::forgePanel_no_worktree(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/session-busy" => Ok(Some(Self::forgePanel_session_busy(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/not-waiting" => Ok(Some(Self::forgePanel_not_waiting(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/restore-failed" => Ok(Some(Self::forgePanel_restore_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/not-bound" => Ok(Some(Self::forgePanel_not_bound(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/stale-head" => Ok(Some(Self::forgePanel_stale_head(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/action-failed" => Ok(Some(Self::forgePanel_action_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/action-unknown" => Ok(Some(Self::forgePanel_action_unknown(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/not-a-checkout" => Ok(Some(Self::forgePanel_not_a_checkout(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/no-fork-point" => Ok(Some(Self::forgePanel_no_fork_point(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/base-missing" => Ok(Some(Self::forgePanel_base_missing(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/head-missing" => Ok(Some(Self::forgePanel_head_missing(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/no-working-tree" => Ok(Some(Self::forgePanel_no_working_tree(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/filter-config-failed" => Ok(Some(Self::forgePanel_filter_config_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/diff-too-large" => Ok(Some(Self::forgePanel_diff_too_large(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/checks-failed" => Ok(Some(Self::forgePanel_checks_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/diff-failed" => Ok(Some(Self::forgePanel_diff_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/commits-missing" => Ok(Some(Self::forgePanel_commits_missing(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/commits-not-linear" => Ok(Some(Self::forgePanel_commits_not_linear(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/local-stale" => Ok(Some(Self::forgePanel_local_stale(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/local-path-replaced" => Ok(Some(Self::forgePanel_local_path_replaced(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/viewed-failed" => Ok(Some(Self::forgePanel_viewed_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/reviewers-failed" => Ok(Some(Self::forgePanel_reviewers_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/description-failed" => Ok(Some(Self::forgePanel_description_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/activity-failed" => Ok(Some(Self::forgePanel_activity_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/review-unsupported" => Ok(Some(Self::forgePanel_review_unsupported(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/review-failed" => Ok(Some(Self::forgePanel_review_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/lens-missing" => Ok(Some(Self::forgePanel_lens_missing(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/lens-stale" => Ok(Some(Self::forgePanel_lens_stale(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "forgePanel/lens-failed" => Ok(Some(Self::forgePanel_lens_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "office/document-expired" => Ok(Some(Self::office_document_expired(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "office/frame-retry" => Ok(Some(Self::office_frame_retry(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "deepseekChatImport/owner-only" => Ok(Some(Self::deepseekChatImport_owner_only(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/share-not-found" => Ok(Some(Self::liveshareShares_share_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/share-expired" => Ok(Some(Self::liveshareShares_share_expired(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/missing-share-id" => Ok(Some(Self::liveshareShares_missing_share_id(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/missing-session-ids" => Ok(Some(Self::liveshareShares_missing_session_ids(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/workspace-unavailable" => Ok(Some(Self::liveshareShares_workspace_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/session-workspace-unknown" => Ok(Some(Self::liveshareShares_session_workspace_unknown(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/session-workspace-mismatch" => Ok(Some(Self::liveshareShares_session_workspace_mismatch(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/missing-session-id" => Ok(Some(Self::liveshareShares_missing_session_id(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/missing-permission" => Ok(Some(Self::liveshareShares_missing_permission(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-access-mode" => Ok(Some(Self::liveshareShares_invalid_access_mode(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-ttl" => Ok(Some(Self::liveshareShares_invalid_ttl(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-allows-fork" => Ok(Some(Self::liveshareShares_invalid_allows_fork(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-session-mode" => Ok(Some(Self::liveshareShares_invalid_session_mode(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-capabilities" => Ok(Some(Self::liveshareShares_invalid_capabilities(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-relay" => Ok(Some(Self::liveshareShares_invalid_relay(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/invalid-relay-url" => Ok(Some(Self::liveshareShares_invalid_relay_url(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/relay-url-required" => Ok(Some(Self::liveshareShares_relay_url_required(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/owner-login-required" => Ok(Some(Self::liveshareShares_owner_login_required(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/relay-upgrade-required" => Ok(Some(Self::liveshareShares_relay_upgrade_required(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/relay-unavailable" => Ok(Some(Self::liveshareShares_relay_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/owner-state-unavailable" => Ok(Some(Self::liveshareShares_owner_state_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/owner-state-held" => Ok(Some(Self::liveshareShares_owner_state_held(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/unknown-plugin" => Ok(Some(Self::liveshareShares_unknown_plugin(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/endpoint-not-offered" => Ok(Some(Self::liveshareShares_endpoint_not_offered(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "liveshareShares/audit-unavailable" => Ok(Some(Self::liveshareShares_audit_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "readAloud/message-not-found" => Ok(Some(Self::readAloud_message_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "readAloud/stale-plan" => Ok(Some(Self::readAloud_stale_plan(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "readAloud/synthesis-failed" => Ok(Some(Self::readAloud_synthesis_failed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "llm/model-discovery-rejected" => Ok(Some(Self::llm_model_discovery_rejected(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "agent-preset/no-default" => Ok(Some(Self::agent_preset_no_default(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "agent-preset/not-found" => Ok(Some(Self::agent_preset_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "agent-preset/invalid" => Ok(Some(Self::agent_preset_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "agent-preset/locked" => Ok(Some(Self::agent_preset_locked(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "schedule/input-invalid" => Ok(Some(Self::schedule_input_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "schedule/target-archived" => Ok(Some(Self::schedule_target_archived(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/invalid-time-zone" => Ok(Some(Self::subagent_invalid_time_zone(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/not-resumable" => Ok(Some(Self::subagent_not_resumable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/unauthorized" => Ok(Some(Self::subagent_unauthorized(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/attachment-invalid" => Ok(Some(Self::subagent_attachment_invalid(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/delivery-unavailable" => Ok(Some(Self::subagent_delivery_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/model-unavailable" => Ok(Some(Self::subagent_model_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/model-selection-unavailable" => Ok(Some(Self::subagent_model_selection_unavailable(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "subagent/model-selection-unconfirmed" => Ok(Some(Self::subagent_model_selection_unconfirmed(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/bad-request" => Ok(Some(Self::gateway_bad_request(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/cancelled" => Ok(Some(Self::gateway_cancelled(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "gateway/internal" => Ok(Some(Self::gateway_internal(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            "workspace/not-found" => Ok(Some(Self::workspace_not_found(serde_json::from_str::<WireRecord<_>>(raw.get())?.0))),
            _ => Ok(None),
        }
    }
}
pub const CODES: &[&str] = &[
"gateway/ambiguous-endpoint",
"gateway/arguments-invalid",
"gateway/binding-invalid",
"gateway/context-failed",
"gateway/context-not-found",
"gateway/context-unavailable",
"gateway/definition-unavailable",
"gateway/input-invalid",
"gateway/interactions-forbidden",
"gateway/invocation-unavailable",
"gateway/lookup-failed",
"gateway/lookup-not-found",
"gateway/lookup-unavailable",
"gateway/method-unavailable",
"gateway/peer-disposed",
"gateway/protocol",
"gateway/provider-mismatch",
"gateway/result-invalid",
"gateway/service-unavailable",
"gateway/signature-invalid",
"gateway/uplink-overflow",
"job/not-found",
"remote-access/denied",
"session/observation-ended",
"session/wait-timeout",
"session/provider-credentials-unavailable",
"session/provider-models-unavailable",
"session/model-unavailable",
"session/conflict",
"session/projections-unavailable",
"session/writer-held",
"session/agent-busy",
"session/invalid-time-zone",
"session/workspace-attach-failed",
"agent-preset/conflict",
"session/attachment-invalid",
"session/queue-item-not-found",
"session/steer-unavailable",
"session/title-invalid",
"session/fork-unavailable",
"session/migration-required",
"subagent/not-found",
"subagent/catalog-diagnostic",
"settings/rejected",
"settings/conflict",
"credential/rejected",
"terminal/view",
"terminal/unavailable",
"terminal/control-unavailable",
"terminal/limit-reached",
"workspace/invalid-path",
"workspace/name-conflict",
"workspace/session-active",
"workspace/move-invalid",
"directory-picker/unavailable",
"directory-picker/unreadable",
"directory-picker/exists",
"directory-picker/create-failed",
"workspace-file/unsupported-address",
"workspace-file/unknown-workspace",
"workspace-file/search-failed",
"workspace-file/watch-unsupported",
"workspace-file/not-found",
"workspace-file/outside-workspace",
"workspace-file/too-large",
"workspace-file/not-text",
"workspace-file/not-regular-file",
"workspace-file/not-directory",
"plugin-manager/unknown-bundle",
"plugin-manager/invalid-language",
"plugin-manager/detail-unavailable",
"plugin-market/invalid-index-url",
"plugin-market/unknown-index",
"plugin-market/fetch-failed",
"plugin-market/invalid-index",
"plugin-market/invalid-query",
"plugin-market/settings-unavailable",
"plugin-market/unknown-plugin",
"plugin-market/detail-unavailable",
"pairing/read-failed",
"remote-connection/owner-required",
"remote-connection/disposed",
"remote-connection/unavailable",
"remote-connection/token-unavailable",
"remote-connection/url-too-long",
"plan/invalid-address",
"plan/not-found",
"plan/read-failed",
"session-status/not-found",
"session-status/unavailable",
"session/not-found",
"document-render/failed",
"speech/invalid-audio",
"speech/transcription-failed",
"connectors/conflict",
"connectors/refused",
"cotTranslation/failed",
"forgePanel/unrecognized-url",
"forgePanel/session-started",
"forgePanel/worktrees-unavailable",
"forgePanel/invalid-branch",
"forgePanel/invalid-name",
"forgePanel/branch-exists",
"forgePanel/no-worktree",
"forgePanel/session-busy",
"forgePanel/not-waiting",
"forgePanel/restore-failed",
"forgePanel/not-bound",
"forgePanel/stale-head",
"forgePanel/action-failed",
"forgePanel/action-unknown",
"forgePanel/not-a-checkout",
"forgePanel/no-fork-point",
"forgePanel/base-missing",
"forgePanel/head-missing",
"forgePanel/no-working-tree",
"forgePanel/filter-config-failed",
"forgePanel/diff-too-large",
"forgePanel/checks-failed",
"forgePanel/diff-failed",
"forgePanel/commits-missing",
"forgePanel/commits-not-linear",
"forgePanel/local-stale",
"forgePanel/local-path-replaced",
"forgePanel/viewed-failed",
"forgePanel/reviewers-failed",
"forgePanel/description-failed",
"forgePanel/activity-failed",
"forgePanel/review-unsupported",
"forgePanel/review-failed",
"forgePanel/lens-missing",
"forgePanel/lens-stale",
"forgePanel/lens-failed",
"office/document-expired",
"office/frame-retry",
"deepseekChatImport/owner-only",
"liveshareShares/share-not-found",
"liveshareShares/share-expired",
"liveshareShares/missing-share-id",
"liveshareShares/missing-session-ids",
"liveshareShares/workspace-unavailable",
"liveshareShares/session-workspace-unknown",
"liveshareShares/session-workspace-mismatch",
"liveshareShares/missing-session-id",
"liveshareShares/missing-permission",
"liveshareShares/invalid-access-mode",
"liveshareShares/invalid-ttl",
"liveshareShares/invalid-allows-fork",
"liveshareShares/invalid-session-mode",
"liveshareShares/invalid-capabilities",
"liveshareShares/invalid-relay",
"liveshareShares/invalid-relay-url",
"liveshareShares/relay-url-required",
"liveshareShares/owner-login-required",
"liveshareShares/relay-upgrade-required",
"liveshareShares/relay-unavailable",
"liveshareShares/owner-state-unavailable",
"liveshareShares/owner-state-held",
"liveshareShares/unknown-plugin",
"liveshareShares/endpoint-not-offered",
"liveshareShares/audit-unavailable",
"readAloud/message-not-found",
"readAloud/stale-plan",
"readAloud/synthesis-failed",
"llm/model-discovery-rejected",
"agent-preset/no-default",
"agent-preset/not-found",
"agent-preset/invalid",
"agent-preset/locked",
"schedule/input-invalid",
"schedule/target-archived",
"subagent/invalid-time-zone",
"subagent/not-resumable",
"subagent/unauthorized",
"subagent/attachment-invalid",
"subagent/delivery-unavailable",
"subagent/model-unavailable",
"subagent/model-selection-unavailable",
"subagent/model-selection-unconfirmed",
"gateway/bad-request",
"gateway/cancelled",
"gateway/internal",
"workspace/not-found"
];
