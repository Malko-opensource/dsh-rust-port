#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SessionId = crate::brands::port_types_22a48cfd3f08::T_SessionId;
pub type T_SessionSeq = crate::brands::port_types_22a48cfd3f08::T_SessionSeq;
pub type T_SessionLogOffset = crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset;
pub type T_OptionalSessionSeq = Nullable<T_SessionSeq>;
crate::wire_choices!(T_SessionOrigin, V0 => "subagent", V1 => "side");
crate::named_wire_record!(T_SessionHeaderMeta {
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "parentSession", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parentSession: MaybeMissing<T_SessionId>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireNumber>,
    #[serde(rename = "isSeeded", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_isSeeded: MaybeMissing<bool>,
    #[serde(rename = "origin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_origin: MaybeMissing<T_SessionOrigin>,
    #[serde(rename = "delegationDepth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_delegationDepth: MaybeMissing<WireNumber>,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::wire_choices!(T_SessionSeedEventState, V0 => "detached", V1 => "shared-frozen");
crate::wire_choices!(N_26_N_18_T_AgentCancelCause_V0_f_kind, V0 => "user");
crate::named_wire_record!(N_18_T_AgentCancelCause_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_AgentCancelCause_V0_f_kind,
});
crate::wire_choices!(N_26_N_18_T_AgentCancelCause_V1_f_kind, V0 => "parent");
crate::named_wire_record!(N_18_T_AgentCancelCause_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_AgentCancelCause_V1_f_kind,
});
crate::wire_choices!(N_26_N_18_T_AgentCancelCause_V2_f_kind, V0 => "hook");
crate::named_wire_record!(N_18_T_AgentCancelCause_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_AgentCancelCause_V2_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::wire_choices!(N_26_N_18_T_AgentCancelCause_V3_f_kind, V0 => "disposed");
crate::named_wire_record!(N_18_T_AgentCancelCause_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_AgentCancelCause_V3_f_kind,
});
crate::tagged_wire_union!(T_AgentCancelCause, "kind",
    V0(N_18_T_AgentCancelCause_V0) => ["user"],
    V1(N_18_T_AgentCancelCause_V1) => ["parent"],
    V2(N_18_T_AgentCancelCause_V2) => ["hook"],
    V3(N_18_T_AgentCancelCause_V3) => ["disposed"],
);
impl T_AgentCancelCause {
    pub fn from_user() -> Self { Self::V0(N_18_T_AgentCancelCause_V0 { f_kind: N_26_N_18_T_AgentCancelCause_V0_f_kind::V0 }) }
    pub fn from_parent() -> Self { Self::V1(N_18_T_AgentCancelCause_V1 { f_kind: N_26_N_18_T_AgentCancelCause_V1_f_kind::V0 }) }
    pub fn from_hook(f_reason: WireText) -> Self { Self::V2(N_18_T_AgentCancelCause_V2 { f_kind: N_26_N_18_T_AgentCancelCause_V2_f_kind::V0, f_reason }) }
    pub fn from_disposed() -> Self { Self::V3(N_18_T_AgentCancelCause_V3 { f_kind: N_26_N_18_T_AgentCancelCause_V3_f_kind::V0 }) }
}
crate::wire_choices!(N_28_N_20_T_TurnEndCancelCause_V0_f_kind, V0 => "user");
crate::named_wire_record!(N_20_T_TurnEndCancelCause_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_TurnEndCancelCause_V0_f_kind,
});
crate::wire_choices!(N_28_N_20_T_TurnEndCancelCause_V1_f_kind, V0 => "parent");
crate::named_wire_record!(N_20_T_TurnEndCancelCause_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_TurnEndCancelCause_V1_f_kind,
});
crate::wire_choices!(N_28_N_20_T_TurnEndCancelCause_V2_f_kind, V0 => "hook");
crate::named_wire_record!(N_20_T_TurnEndCancelCause_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_TurnEndCancelCause_V2_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::wire_choices!(N_28_N_20_T_TurnEndCancelCause_V3_f_kind, V0 => "disposed");
crate::named_wire_record!(N_20_T_TurnEndCancelCause_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_TurnEndCancelCause_V3_f_kind,
});
crate::wire_choices!(N_28_N_20_T_TurnEndCancelCause_V4_f_kind, V0 => "legacy");
crate::named_wire_record!(N_20_T_TurnEndCancelCause_V4 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_TurnEndCancelCause_V4_f_kind,
});
crate::tagged_wire_union!(T_TurnEndCancelCause, "kind",
    V0(N_20_T_TurnEndCancelCause_V0) => ["user"],
    V1(N_20_T_TurnEndCancelCause_V1) => ["parent"],
    V2(N_20_T_TurnEndCancelCause_V2) => ["hook"],
    V3(N_20_T_TurnEndCancelCause_V3) => ["disposed"],
    V4(N_20_T_TurnEndCancelCause_V4) => ["legacy"],
);
impl T_TurnEndCancelCause {
    pub fn from_user() -> Self { Self::V0(N_20_T_TurnEndCancelCause_V0 { f_kind: N_28_N_20_T_TurnEndCancelCause_V0_f_kind::V0 }) }
    pub fn from_parent() -> Self { Self::V1(N_20_T_TurnEndCancelCause_V1 { f_kind: N_28_N_20_T_TurnEndCancelCause_V1_f_kind::V0 }) }
    pub fn from_hook(f_reason: WireText) -> Self { Self::V2(N_20_T_TurnEndCancelCause_V2 { f_kind: N_28_N_20_T_TurnEndCancelCause_V2_f_kind::V0, f_reason }) }
    pub fn from_disposed() -> Self { Self::V3(N_20_T_TurnEndCancelCause_V3 { f_kind: N_28_N_20_T_TurnEndCancelCause_V3_f_kind::V0 }) }
    pub fn from_legacy() -> Self { Self::V4(N_20_T_TurnEndCancelCause_V4 { f_kind: N_28_N_20_T_TurnEndCancelCause_V4_f_kind::V0 }) }
}
crate::wire_choices!(N_35_N_18_T_TurnEndReasonMap_f_completed_f_kind, V0 => "completed");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_completed {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_18_T_TurnEndReasonMap_f_completed_f_kind,
});
crate::wire_choices!(N_33_N_18_T_TurnEndReasonMap_f_aborted_f_kind, V0 => "aborted");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_aborted {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_18_T_TurnEndReasonMap_f_aborted_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_TurnEndCancelCause,
});
crate::wire_choices!(N_33_N_18_T_TurnEndReasonMap_f_blocked_f_kind, V0 => "blocked");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_blocked {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_18_T_TurnEndReasonMap_f_blocked_f_kind,
});
crate::wire_choices!(N_31_N_18_T_TurnEndReasonMap_f_error_f_kind, V0 => "error");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_error {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_18_T_TurnEndReasonMap_f_error_f_kind,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: crate::wire_records::port_types_bc0471a62bde::T_LlmFailure,
});
crate::wire_choices!(N_36_N_18_T_TurnEndReasonMap_f_max_tokens_f_kind, V0 => "max-tokens");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_max_tokens {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_36_N_18_T_TurnEndReasonMap_f_max_tokens_f_kind,
});
crate::wire_choices!(N_37_N_18_T_TurnEndReasonMap_f_interrupted_f_kind, V0 => "interrupted");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_interrupted {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_37_N_18_T_TurnEndReasonMap_f_interrupted_f_kind,
});
crate::wire_choices!(N_32_N_18_T_TurnEndReasonMap_f_forked_f_kind, V0 => "forked");
crate::named_wire_record!(N_18_T_TurnEndReasonMap_f_forked {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_18_T_TurnEndReasonMap_f_forked_f_kind,
});
crate::named_wire_record!(T_TurnEndReasonMap {
    #[serde(rename = "completed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completed: N_18_T_TurnEndReasonMap_f_completed,
    #[serde(rename = "aborted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_aborted: N_18_T_TurnEndReasonMap_f_aborted,
    #[serde(rename = "blocked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blocked: N_18_T_TurnEndReasonMap_f_blocked,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_18_T_TurnEndReasonMap_f_error,
    #[serde(rename = "max-tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max_tokens: N_18_T_TurnEndReasonMap_f_max_tokens,
    #[serde(rename = "interrupted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_interrupted: N_18_T_TurnEndReasonMap_f_interrupted,
    #[serde(rename = "forked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_forked: N_18_T_TurnEndReasonMap_f_forked,
});
crate::named_wire_record!(T_RequestContext {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "contextWindow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contextWindow: MaybeMissing<WireNumber>,
    #[serde(rename = "systemPromptUpdate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_systemPromptUpdate: MaybeMissing<crate::wire_records::port_types_bc0471a62bde::T_SystemPromptUpdate>,
});
crate::wire_choices!(T_RequestHeaderReason, V0 => "initial", V1 => "resume", V2 => "change", V3 => "series");
crate::wire_choices!(T_SurfaceEventType, V0 => "system/message", V1 => "developer/message", V2 => "user/message", V3 => "assistant/message", V4 => "tool/result");
crate::wire_choices!(N_11_T_SurfaceOp_Text, V0 => "append");
crate::wire_choices!(N_23_N_11_T_SurfaceOp_Object_f_op, V0 => "replace");
crate::named_wire_record!(N_11_T_SurfaceOp_Object {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_23_N_11_T_SurfaceOp_Object_f_op,
    #[serde(rename = "startSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startSeq: T_SessionSeq,
    #[serde(rename = "endSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endSeq: T_SessionSeq,
});
crate::wire_shape_union!(T_SurfaceOp, Text(N_11_T_SurfaceOp_Text), Object(N_11_T_SurfaceOp_Object));
crate::named_wire_record!(T_SessionEventField_30a4e4f968f7 {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: WireNumber,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "arguments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arguments: WireText,
});
pub type T_SessionEventField_4a776dabd389 = crate::brands::port_brand_11ab5567af1f::T_ToolCallId;
