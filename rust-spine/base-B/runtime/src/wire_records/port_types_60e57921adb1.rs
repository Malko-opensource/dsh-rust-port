#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(T_PluginOptionValue, Text(WireText), Number(WireNumber), Bool(bool), Array(Vec<WireText>));
pub type T_PluginOptions = crate::wire::WireMap<T_PluginOptionValue>;
crate::wire_choices!(T_ModTier, V0 => "prepend", V1 => "user", V2 => "append", V3 => "builtin", V4 => "core");
crate::named_wire_record!(T_HookOrigin {
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "tier", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tier: T_ModTier,
});
crate::wire_choices!(N_13_T_HookFailure_f_kind, V0 => "throw", V1 => "timeout");
crate::named_wire_record!(T_HookFailure {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_13_T_HookFailure_f_kind,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_HookBudget {
    #[serde(rename = "ms", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ms: WireNumber,
    #[serde(rename = "remainingMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remainingMs: WireNumber,
});
crate::named_wire_record!(T_SessionStartInput {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "surface", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_surface: Nullable<WireText>,
    #[serde(rename = "isInteractive", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isInteractive: bool,
});
crate::named_wire_record!(T_SessionStartResult {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
});
crate::wire_choices!(N_17_T_SessionEndInput_f_reason, V0 => "clear", V1 => "logout", V2 => "prompt_input_exit", V3 => "resume", V4 => "other");
crate::named_wire_record!(T_SessionEndInput {
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_17_T_SessionEndInput_f_reason,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(T_SessionEndResult {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::wire_choices!(N_22_N_14_T_PromptOrigin_V0_f_kind, V0 => "composer");
crate::named_wire_record!(N_14_T_PromptOrigin_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_PromptOrigin_V0_f_kind,
});
crate::wire_choices!(N_22_N_14_T_PromptOrigin_V1_f_kind, V0 => "plugin");
crate::named_wire_record!(N_14_T_PromptOrigin_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_PromptOrigin_V1_f_kind,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::tagged_wire_union!(T_PromptOrigin, "kind",
    V0(N_14_T_PromptOrigin_V0) => ["composer"],
    V1(N_14_T_PromptOrigin_V1) => ["plugin"],
);
impl T_PromptOrigin {
    pub fn from_composer() -> Self { Self::V0(N_14_T_PromptOrigin_V0 { f_kind: N_22_N_14_T_PromptOrigin_V0_f_kind::V0 }) }
    pub fn from_plugin(f_name: WireText) -> Self { Self::V1(N_14_T_PromptOrigin_V1 { f_kind: N_22_N_14_T_PromptOrigin_V1_f_kind::V0, f_name }) }
}
crate::named_wire_record!(T_PromptSubmitInput {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "context", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_context: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "turnId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_turnId: MaybeMissing<WireText>,
    #[serde(rename = "wait", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wait: bool,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: T_PromptOrigin,
});
crate::named_wire_record!(T_TurnStartInput {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "turnId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turnId: WireText,
    #[serde(rename = "agentId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentId: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_TurnStartResult {
    #[serde(rename = "turnId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turnId: WireText,
});
crate::named_wire_record!(T_TurnUsage {
    #[serde(rename = "input_tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input_tokens: WireNumber,
    #[serde(rename = "output_tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output_tokens: WireNumber,
    #[serde(rename = "cache_read_input_tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cache_read_input_tokens: WireNumber,
    #[serde(rename = "cache_creation_input_tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cache_creation_input_tokens: WireNumber,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::wire_choices!(N_19_T_TurnCompleteInput_f_reason, V0 => "answer", V1 => "aborted", V2 => "error");
crate::named_wire_record!(T_TurnCompleteInput {
    #[serde(rename = "turnId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turnId: WireText,
    #[serde(rename = "answer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_answer: WireText,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
    #[serde(rename = "isAborted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isAborted: bool,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_19_T_TurnCompleteInput_f_reason,
    #[serde(rename = "agentId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentId: MaybeMissing<WireText>,
    #[serde(rename = "usage", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_usage: MaybeMissing<T_TurnUsage>,
});
crate::named_wire_record!(T_TurnCompleteResult {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_CommandRunInput {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: WireText,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: T_PromptOrigin,
});
crate::named_wire_record!(T_CommandRunResult {
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_CommandSpec {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "argumentHint", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_argumentHint: MaybeMissing<WireText>,
    #[serde(rename = "immediate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_immediate: MaybeMissing<True>,
});
crate::wire_choices!(N_13_T_CommandInfo_f_source, V0 => "builtin", V1 => "plugin", V2 => "user", V3 => "mcp");
crate::named_wire_record!(T_CommandInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: N_13_T_CommandInfo_f_source,
    #[serde(rename = "plugin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_plugin: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ToolInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::wire_choices!(N_16_T_SessionVersion_f_engine, V0 => "deepseek-harness");
crate::named_wire_record!(T_SessionVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "engine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_engine: N_16_T_SessionVersion_f_engine,
});
crate::named_wire_record!(T_AskOptions {
    #[serde(rename = "options", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_options: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "header", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_header: MaybeMissing<WireText>,
    #[serde(rename = "multiSelect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_multiSelect: MaybeMissing<True>,
});
crate::wire_choices!(N_14_T_UiLogOptions_f_to, V0 => "transcript", V1 => "debug");
crate::named_wire_record!(T_UiLogOptions {
    #[serde(rename = "to", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_to: MaybeMissing<N_14_T_UiLogOptions_f_to>,
});
crate::named_wire_record!(T_ToastOptions {
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_PaneOpenArgs {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "focus", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_focus: MaybeMissing<True>,
    #[serde(rename = "closeOnEscape", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_closeOnEscape: MaybeMissing<True>,
    #[serde(rename = "holdToasts", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_holdToasts: MaybeMissing<True>,
    #[serde(rename = "rows", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_rows: MaybeMissing<WireNumber>,
    #[serde(rename = "columns", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_columns: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_PaneOpenResult {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "isPlaced", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isPlaced: bool,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_StateRef {
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
});
crate::wire_choices!(N_9_T_FsEntry_f_kind, V0 => "file", V1 => "dir", V2 => "other");
crate::named_wire_record!(T_FsEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_9_T_FsEntry_f_kind,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "isLink", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isLink: bool,
});
crate::wire_choices!(N_8_T_FsStat_f_kind, V0 => "file", V1 => "dir", V2 => "other");
crate::named_wire_record!(T_FsStat {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_8_T_FsStat_f_kind,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "mtimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mtimeMs: WireNumber,
    #[serde(rename = "isLink", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isLink: bool,
});
crate::named_wire_record!(T_ProcessRunInit {
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ProcessRunResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
crate::named_wire_record!(T_HttpInit {
    #[serde(rename = "method", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_method: MaybeMissing<WireText>,
    #[serde(rename = "headers", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headers: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "body", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_body: MaybeMissing<WireText>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_HttpResponse {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: WireNumber,
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: bool,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_PromptSubmitArgs {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "asUser", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_asUser: MaybeMissing<bool>,
});
