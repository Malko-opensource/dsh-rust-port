#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LlmFailure {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "status", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_status: MaybeMissing<WireNumber>,
    #[serde(rename = "providerRetryAfterMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_providerRetryAfterMs: MaybeMissing<WireNumber>,
    #[serde(rename = "requestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestId: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ProviderRequestId>,
    #[serde(rename = "offloadImages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offloadImages: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_11_T_TextBlock_f_type, V0 => "text");
crate::named_wire_record!(T_TextBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_11_T_TextBlock_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_16_T_ReasoningBlock_f_type, V0 => "reasoning");
crate::named_wire_record!(T_ReasoningBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_16_T_ReasoningBlock_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_12_T_ImageBlock_f_type, V0 => "image");
crate::named_wire_record!(T_ImageBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_12_T_ImageBlock_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef,
    #[serde(rename = "offloaded", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offloaded: MaybeMissing<True>,
});
crate::wire_choices!(N_11_T_FileBlock_f_type, V0 => "file");
crate::named_wire_record!(T_FileBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_11_T_FileBlock_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_FileAttachmentRef,
});
crate::wire_choices!(N_15_T_ToolCallBlock_f_type, V0 => "tool-call");
crate::named_wire_record!(T_ToolCallBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_15_T_ToolCallBlock_f_type,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "arguments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arguments: WireText,
});
crate::wire_choices!(N_18_T_ToolRemovalBlock_f_type, V0 => "tool-removal");
crate::named_wire_record!(T_ToolRemovalBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_18_T_ToolRemovalBlock_f_type,
    #[serde(rename = "toolName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolName: WireText,
});
crate::wire_choices!(N_29_N_17_T_FinishReasonMap_f_stop_f_kind, V0 => "stop");
crate::named_wire_record!(N_17_T_FinishReasonMap_f_stop {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_17_T_FinishReasonMap_f_stop_f_kind,
});
crate::wire_choices!(N_35_N_17_T_FinishReasonMap_f_tool_calls_f_kind, V0 => "tool-calls");
crate::named_wire_record!(N_17_T_FinishReasonMap_f_tool_calls {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_17_T_FinishReasonMap_f_tool_calls_f_kind,
});
crate::wire_choices!(N_35_N_17_T_FinishReasonMap_f_max_tokens_f_kind, V0 => "max-tokens");
crate::named_wire_record!(N_17_T_FinishReasonMap_f_max_tokens {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_17_T_FinishReasonMap_f_max_tokens_f_kind,
});
crate::wire_choices!(N_32_N_17_T_FinishReasonMap_f_aborted_f_kind, V0 => "aborted");
crate::named_wire_record!(N_17_T_FinishReasonMap_f_aborted {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_17_T_FinishReasonMap_f_aborted_f_kind,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_LlmFailure,
});
crate::wire_choices!(N_30_N_17_T_FinishReasonMap_f_error_f_kind, V0 => "error");
crate::named_wire_record!(N_17_T_FinishReasonMap_f_error {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_17_T_FinishReasonMap_f_error_f_kind,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_LlmFailure,
});
crate::named_wire_record!(T_FinishReasonMap {
    #[serde(rename = "stop", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stop: N_17_T_FinishReasonMap_f_stop,
    #[serde(rename = "tool-calls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tool_calls: N_17_T_FinishReasonMap_f_tool_calls,
    #[serde(rename = "max-tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max_tokens: N_17_T_FinishReasonMap_f_max_tokens,
    #[serde(rename = "aborted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_aborted: N_17_T_FinishReasonMap_f_aborted,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_17_T_FinishReasonMap_f_error,
});
crate::named_wire_record!(T_TokenUsage {
    #[serde(rename = "inputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inputTokens: WireNumber,
    #[serde(rename = "outputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputTokens: WireNumber,
    #[serde(rename = "totalTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_totalTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "cacheReadTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cacheReadTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "cacheWriteTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cacheWriteTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "reasoningTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningTokens: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_LlmImageRequestPrice {
    #[serde(rename = "visualTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visualTokens: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_LlmProviderInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(N_18_T_ModelModalityMap_f_text, V0 => "text");
crate::wire_choices!(N_18_T_ModelModalityMap_f_image, V0 => "image");
crate::named_wire_record!(T_ModelModalityMap {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: N_18_T_ModelModalityMap_f_text,
    #[serde(rename = "image", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_image: N_18_T_ModelModalityMap_f_image,
});
crate::named_wire_record!(T_LlmNativeAuth {
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: Vec<WireText>,
    #[serde(rename = "oauth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oauth: bool,
});
crate::named_wire_record!(T_LlmConfigurableProvider {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "displayName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayName: WireText,
    #[serde(rename = "settingsNs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_settingsNs: WireText,
    #[serde(rename = "settingsPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_settingsPath: Vec<WireText>,
    #[serde(rename = "declared", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_declared: MaybeMissing<bool>,
    #[serde(rename = "defaultBaseURL", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultBaseURL: MaybeMissing<WireText>,
    #[serde(rename = "baseURLEnv", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseURLEnv: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "nativeAuth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeAuth: MaybeMissing<T_LlmNativeAuth>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_LlmModelDiscoveryRequest {
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "baseURL", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseURL: MaybeMissing<WireText>,
    #[serde(rename = "api", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_api: MaybeMissing<WireText>,
    #[serde(rename = "apiKey", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_apiKey: MaybeMissing<WireText>,
});
crate::wire_choices!(T_LlmModelBadgeTone, V0 => "neutral", V1 => "info", V2 => "success", V3 => "warning");
crate::named_wire_record!(T_LlmModelContext {
    #[serde(rename = "contextWindow", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contextWindow: WireNumber,
});
crate::wire_choices!(N_23_T_LlmImageRequestBudget_f_representation, V0 => "raw", V1 => "base64");
crate::named_wire_record!(T_LlmImageRequestBudget {
    #[serde(rename = "representation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_representation: N_23_T_LlmImageRequestBudget_f_representation,
    #[serde(rename = "maxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxImages: MaybeMissing<WireNumber>,
    #[serde(rename = "byteQuantum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_byteQuantum: MaybeMissing<WireNumber>,
    #[serde(rename = "countQuantum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_countQuantum: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_LlmReasoningEffortInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_LlmModelReasoningInfo {
    #[serde(rename = "efforts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_efforts: Vec<T_LlmReasoningEffortInfo>,
    #[serde(rename = "defaultEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
});
crate::wire_choices!(T_SystemPromptUpdate, V0 => "in-history");
crate::wire_choices!(T_ToolUpdate, V0 => "in-history", V1 => "addition-only");
pub use crate::wire_records::port_message_8794d8f04901::T_ToolMessageSource as T_ToolMessageSource;
pub use crate::brands::port_brand_11ab5567af1f::T_MessageId as T_MessageId;
pub use crate::brands::port_brand_11ab5567af1f::T_ToolCallId as T_ToolCallId;
pub use crate::brands::port_brand_11ab5567af1f::T_ProviderRequestId as T_ProviderRequestId;
pub use crate::brands::port_brand_11ab5567af1f::T_LlmAttemptId as T_LlmAttemptId;
pub use crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId as T_ReasoningEffortId;
