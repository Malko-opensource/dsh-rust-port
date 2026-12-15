#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DeepseekChatImportFailureReason, V0 => "too-large", V1 => "unreadable-archive", V2 => "missing-manifest", V3 => "missing-index", V4 => "unsupported-version", V5 => "no-conversations", V6 => "workspace-not-found", V7 => "busy");
crate::named_wire_record!(T_DeepseekChatImportSkip {
    #[serde(rename = "conversationId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_conversationId: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: Nullable<WireText>,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::named_wire_record!(T_DeepseekChatImportResult {
    #[serde(rename = "workspaceId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceId: WireText,
    #[serde(rename = "workspacePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspacePath: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "conversationCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_conversationCount: WireNumber,
    #[serde(rename = "omittedByLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedByLimit: WireNumber,
    #[serde(rename = "skipped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_skipped: Vec<T_DeepseekChatImportSkip>,
});
crate::named_wire_record!(T_DeepseekChatImportLimits {
    #[serde(rename = "maxUploadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxUploadBytes: WireNumber,
});
crate::named_wire_record!(N_28_T_DeepseekChatImportResponse_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_DeepseekChatImportResult,
});
crate::named_wire_record!(N_36_N_28_T_DeepseekChatImportResponse_V1_f_error {
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_DeepseekChatImportFailureReason,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(N_28_T_DeepseekChatImportResponse_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_36_N_28_T_DeepseekChatImportResponse_V1_f_error,
});
crate::tagged_wire_union!(T_DeepseekChatImportResponse, "ok", bool;
    V0(N_28_T_DeepseekChatImportResponse_V0) => [true],
    V1(N_28_T_DeepseekChatImportResponse_V1) => [false],
);
impl T_DeepseekChatImportResponse {
    pub fn from_true(f_value: T_DeepseekChatImportResult) -> Self { Self::V0(N_28_T_DeepseekChatImportResponse_V0 { f_ok: crate::wire::LiteralBool::<true>, f_value }) }
    pub fn from_false(f_error: N_36_N_28_T_DeepseekChatImportResponse_V1_f_error) -> Self { Self::V1(N_28_T_DeepseekChatImportResponse_V1 { f_ok: crate::wire::LiteralBool::<false>, f_error }) }
}
crate::wire_choices!(N_32_N_24_T_DeepseekChatImportLine_V0_f_type, V0 => "progress");
crate::named_wire_record!(N_24_T_DeepseekChatImportLine_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_32_N_24_T_DeepseekChatImportLine_V0_f_type,
    #[serde(rename = "done", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_done: WireNumber,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::wire_choices!(N_32_N_24_T_DeepseekChatImportLine_V1_f_type, V0 => "outcome");
crate::named_wire_record!(N_24_T_DeepseekChatImportLine_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_32_N_24_T_DeepseekChatImportLine_V1_f_type,
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: T_DeepseekChatImportResponse,
});
crate::tagged_wire_union!(T_DeepseekChatImportLine, "type",
    V0(N_24_T_DeepseekChatImportLine_V0) => ["progress"],
    V1(N_24_T_DeepseekChatImportLine_V1) => ["outcome"],
);
impl T_DeepseekChatImportLine {
    pub fn from_progress(f_done: WireNumber, f_total: WireNumber) -> Self { Self::V0(N_24_T_DeepseekChatImportLine_V0 { f_type: N_32_N_24_T_DeepseekChatImportLine_V0_f_type::V0, f_done, f_total }) }
    pub fn from_outcome(f_outcome: T_DeepseekChatImportResponse) -> Self { Self::V1(N_24_T_DeepseekChatImportLine_V1 { f_type: N_32_N_24_T_DeepseekChatImportLine_V1_f_type::V0, f_outcome }) }
}
