#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ImSourceId = crate::brands::port_api_56c75594055e::T_ImSourceId;
pub type T_ImChatKey = crate::brands::port_api_56c75594055e::T_ImChatKey;
pub type T_ImMessageKey = crate::brands::port_api_56c75594055e::T_ImMessageKey;
crate::named_wire_record!(T_ImCommand {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "rawInput", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawInput: WireText,
});
crate::wire_choices!(N_19_N_11_T_ImOutcome_V0_f_kind, V0 => "handled");
crate::named_wire_record!(N_11_T_ImOutcome_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_N_11_T_ImOutcome_V0_f_kind,
    #[serde(rename = "by", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_by: WireText,
    #[serde(rename = "sessions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessions: MaybeMissing<Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>>,
});
crate::wire_choices!(N_19_N_11_T_ImOutcome_V1_f_kind, V0 => "ignored");
crate::named_wire_record!(N_11_T_ImOutcome_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_N_11_T_ImOutcome_V1_f_kind,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_ImOutcome, "kind",
    V0(N_11_T_ImOutcome_V0) => ["handled"],
    V1(N_11_T_ImOutcome_V1) => ["ignored"],
);
impl T_ImOutcome {
    pub fn from_handled(f_by: WireText, f_sessions: MaybeMissing<Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>>) -> Self { Self::V0(N_11_T_ImOutcome_V0 { f_kind: N_19_N_11_T_ImOutcome_V0_f_kind::V0, f_by, f_sessions }) }
    pub fn from_ignored(f_reason: MaybeMissing<WireText>) -> Self { Self::V1(N_11_T_ImOutcome_V1 { f_kind: N_19_N_11_T_ImOutcome_V1_f_kind::V0, f_reason }) }
}
crate::wire_choices!(T_ImDeliveryMode, V0 => "steer", V1 => "followup", V2 => "inject");
crate::wire_choices!(N_16_T_ImSourceConfig_f_store, V0 => "all", V1 => "addressed");
crate::named_wire_record!(T_ImSourceConfig {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "bot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bot: WireText,
    #[serde(rename = "chats", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chats: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "users", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_users: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "store", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_store: N_16_T_ImSourceConfig_f_store,
});
crate::named_wire_record!(N_20_T_ImDispatcherConfig_f_restrict {
    #[serde(rename = "allow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allow: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "deny", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deny: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(N_20_T_ImDispatcherConfig_f_prompt {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "order", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_order: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_ImDispatcherConfig {
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: WireText,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: WireText,
    #[serde(rename = "delivery", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delivery: T_ImDeliveryMode,
    #[serde(rename = "restrict", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restrict: MaybeMissing<N_20_T_ImDispatcherConfig_f_restrict>,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: N_20_T_ImDispatcherConfig_f_prompt,
});
crate::named_wire_record!(N_23_N_10_T_ImConfig_f_media_f_source {
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: bool,
    #[serde(rename = "internal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_internal: bool,
});
crate::named_wire_record!(N_10_T_ImConfig_f_media {
    #[serde(rename = "download", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_download: bool,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "maxItems", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxItems: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: N_23_N_10_T_ImConfig_f_media_f_source,
});
crate::named_wire_record!(N_10_T_ImConfig_f_send {
    #[serde(rename = "maxMediaBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMediaBytes: WireNumber,
    #[serde(rename = "operationTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operationTimeoutMs: WireNumber,
});
crate::named_wire_record!(N_10_T_ImConfig_f_tools {
    #[serde(rename = "readOnly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readOnly: bool,
    #[serde(rename = "maxReadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReadBytes: WireNumber,
    #[serde(rename = "maxHistoryItems", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxHistoryItems: WireNumber,
    #[serde(rename = "maxMembers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMembers: WireNumber,
    #[serde(rename = "maxMemberPages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMemberPages: WireNumber,
    #[serde(rename = "fileDir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileDir: WireText,
});
crate::named_wire_record!(T_ImConfig {
    #[serde(rename = "sources", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sources: Vec<T_ImSourceConfig>,
    #[serde(rename = "retentionMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retentionMs: WireNumber,
    #[serde(rename = "maxRecords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRecords: WireNumber,
    #[serde(rename = "maxInputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxInputBytes: WireNumber,
    #[serde(rename = "retryIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryIntervalMs: WireNumber,
    #[serde(rename = "platformTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platformTimeoutMs: WireNumber,
    #[serde(rename = "compositionWarnMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compositionWarnMs: WireNumber,
    #[serde(rename = "media", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_media: N_10_T_ImConfig_f_media,
    #[serde(rename = "send", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_send: N_10_T_ImConfig_f_send,
    #[serde(rename = "tools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tools: N_10_T_ImConfig_f_tools,
    #[serde(rename = "defaultDispatch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultDispatch: MaybeMissing<T_ImDispatcherConfig>,
});
crate::named_wire_record!(T_ImComposition {
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "restrict", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restrict: MaybeMissing<crate::wire_records::port_contracts_1ec37cc93711::T_ToolRestriction>,
});
crate::named_wire_record!(T_ImBinding {
    #[serde(rename = "chat", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chat: T_ImChatKey,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "home", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_home: MaybeMissing<bool>,
    #[serde(rename = "thread", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thread: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImSessionFilter {
    #[serde(rename = "owner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_owner: MaybeMissing<WireText>,
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<T_ImChatKey>,
    #[serde(rename = "parent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parent: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_ImResetOptions {
    #[serde(rename = "operationId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_operationId: MaybeMissing<WireText>,
    #[serde(rename = "expectedGeneration", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expectedGeneration: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_19_N_11_T_ImSegment_V0_f_kind, V0 => "reasoning");
crate::named_wire_record!(N_11_T_ImSegment_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_N_11_T_ImSegment_V0_f_kind,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_19_N_11_T_ImSegment_V1_f_kind, V0 => "text");
crate::named_wire_record!(N_11_T_ImSegment_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_N_11_T_ImSegment_V1_f_kind,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_19_N_11_T_ImSegment_V2_f_kind, V0 => "tool");
crate::wire_choices!(N_19_N_11_T_ImSegment_V2_f_status, V0 => "running", V1 => "done", V2 => "error");
crate::named_wire_record!(N_11_T_ImSegment_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_N_11_T_ImSegment_V2_f_kind,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_19_N_11_T_ImSegment_V2_f_status,
    #[serde(rename = "result", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_result: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_ImSegment, "kind",
    V0(N_11_T_ImSegment_V0) => ["reasoning"],
    V1(N_11_T_ImSegment_V1) => ["text"],
    V2(N_11_T_ImSegment_V2) => ["tool"],
);
impl T_ImSegment {
    pub fn from_reasoning(f_text: WireText) -> Self { Self::V0(N_11_T_ImSegment_V0 { f_kind: N_19_N_11_T_ImSegment_V0_f_kind::V0, f_text }) }
    pub fn from_text(f_text: WireText) -> Self { Self::V1(N_11_T_ImSegment_V1 { f_kind: N_19_N_11_T_ImSegment_V1_f_kind::V0, f_text }) }
    pub fn from_tool(f_callId: WireText, f_name: WireText, f_args: WireText, f_status: N_19_N_11_T_ImSegment_V2_f_status, f_result: MaybeMissing<WireText>) -> Self { Self::V2(N_11_T_ImSegment_V2 { f_kind: N_19_N_11_T_ImSegment_V2_f_kind::V0, f_callId, f_name, f_args, f_status, f_result }) }
}
crate::wire_choices!(T_ImActivityChange, V0 => "start", V1 => "delta", V2 => "tool", V3 => "end");
