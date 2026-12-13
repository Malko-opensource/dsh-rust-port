#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_McpAuthorizationReason, V0 => "missing", V1 => "expired", V2 => "binding", V3 => "rejected", V4 => "scope");
crate::named_wire_record!(T_McpCloseResult {
    #[serde(rename = "closeConfirmed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeConfirmed: bool,
    #[serde(rename = "cleanupError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cleanupError: MaybeMissing<WireText>,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V0_f_state, V0 => "closed");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V0_f_state,
    #[serde(rename = "result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_result: T_McpCloseResult,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V1_f_state, V0 => "waiting-credentials");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V1_f_state,
    #[serde(rename = "lastError", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastError: WireText,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V2_f_state, V0 => "waiting-authorization");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V2 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V2_f_state,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_McpAuthorizationReason,
    #[serde(rename = "lastError", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastError: WireText,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V3_f_state, V0 => "connecting");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V3 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V3_f_state,
    #[serde(rename = "attempt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempt: WireNumber,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V4_f_state, V0 => "connected");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V4 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V4_f_state,
    #[serde(rename = "toolCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolCount: WireNumber,
    #[serde(rename = "connectedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectedAt: WireNumber,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V5_f_state, V0 => "reconnecting");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V5 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V5_f_state,
    #[serde(rename = "attempt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempt: WireNumber,
    #[serde(rename = "maxAttempts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAttempts: WireNumber,
    #[serde(rename = "nextRetryAtMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextRetryAtMs: WireNumber,
    #[serde(rename = "lastError", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastError: WireText,
});
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V6_f_state, V0 => "failed");
crate::wire_choices!(N_29_N_21_T_McpConnectionStatus_V6_f_reason, V0 => "gave-up", V1 => "reconnect-disabled", V2 => "unclosed-generation");
crate::named_wire_record!(N_21_T_McpConnectionStatus_V6 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_29_N_21_T_McpConnectionStatus_V6_f_state,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_29_N_21_T_McpConnectionStatus_V6_f_reason,
    #[serde(rename = "lastError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastError: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_McpConnectionStatus, "state",
    V0(N_21_T_McpConnectionStatus_V0) => ["closed"],
    V1(N_21_T_McpConnectionStatus_V1) => ["waiting-credentials"],
    V2(N_21_T_McpConnectionStatus_V2) => ["waiting-authorization"],
    V3(N_21_T_McpConnectionStatus_V3) => ["connecting"],
    V4(N_21_T_McpConnectionStatus_V4) => ["connected"],
    V5(N_21_T_McpConnectionStatus_V5) => ["reconnecting"],
    V6(N_21_T_McpConnectionStatus_V6) => ["failed"],
);
impl T_McpConnectionStatus {
    pub fn from_closed(f_result: T_McpCloseResult) -> Self { Self::V0(N_21_T_McpConnectionStatus_V0 { f_state: N_29_N_21_T_McpConnectionStatus_V0_f_state::V0, f_result }) }
    pub fn from_connecting(f_attempt: WireNumber) -> Self { Self::V3(N_21_T_McpConnectionStatus_V3 { f_state: N_29_N_21_T_McpConnectionStatus_V3_f_state::V0, f_attempt }) }
    pub fn from_connected(f_toolCount: WireNumber, f_connectedAt: WireNumber) -> Self { Self::V4(N_21_T_McpConnectionStatus_V4 { f_state: N_29_N_21_T_McpConnectionStatus_V4_f_state::V0, f_toolCount, f_connectedAt }) }
    pub fn from_reconnecting(f_attempt: WireNumber, f_maxAttempts: WireNumber, f_nextRetryAtMs: WireNumber, f_lastError: WireText) -> Self { Self::V5(N_21_T_McpConnectionStatus_V5 { f_state: N_29_N_21_T_McpConnectionStatus_V5_f_state::V0, f_attempt, f_maxAttempts, f_nextRetryAtMs, f_lastError }) }
    pub fn from_failed(f_reason: N_29_N_21_T_McpConnectionStatus_V6_f_reason, f_lastError: MaybeMissing<WireText>) -> Self { Self::V6(N_21_T_McpConnectionStatus_V6 { f_state: N_29_N_21_T_McpConnectionStatus_V6_f_state::V0, f_reason, f_lastError }) }
}
crate::wire_choices!(T_McpProbeStage, V0 => "connect", V1 => "list");
crate::named_wire_record!(N_17_T_McpProbeSuccess_f_serverInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::named_wire_record!(T_McpProbeSuccess {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "serverInfo", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_serverInfo: MaybeMissing<N_17_T_McpProbeSuccess_f_serverInfo>,
    #[serde(rename = "toolNames", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolNames: Vec<WireText>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
});
crate::named_wire_record!(T_McpProbeFailure {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: T_McpProbeStage,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
});
crate::named_wire_record!(N_24_N_16_T_McpProbeResult_V0_f_serverInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::named_wire_record!(N_16_T_McpProbeResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "serverInfo", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_serverInfo: MaybeMissing<N_24_N_16_T_McpProbeResult_V0_f_serverInfo>,
    #[serde(rename = "toolNames", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolNames: Vec<WireText>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
    #[serde(rename = "closeConfirmed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeConfirmed: bool,
    #[serde(rename = "cleanupError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cleanupError: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_16_T_McpProbeResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: T_McpProbeStage,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "durationMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_durationMs: WireNumber,
    #[serde(rename = "closeConfirmed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeConfirmed: bool,
    #[serde(rename = "cleanupError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cleanupError: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_McpProbeResult, "ok", bool;
    V0(N_16_T_McpProbeResult_V0) => [true],
    V1(N_16_T_McpProbeResult_V1) => [false],
);
impl T_McpProbeResult {
    pub fn from_true(f_serverInfo: MaybeMissing<N_24_N_16_T_McpProbeResult_V0_f_serverInfo>, f_toolNames: Vec<WireText>, f_truncated: bool, f_durationMs: WireNumber, f_closeConfirmed: bool, f_cleanupError: MaybeMissing<WireText>) -> Self { Self::V0(N_16_T_McpProbeResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_serverInfo, f_toolNames, f_truncated, f_durationMs, f_closeConfirmed, f_cleanupError }) }
    pub fn from_false(f_stage: T_McpProbeStage, f_message: WireText, f_durationMs: WireNumber, f_closeConfirmed: bool, f_cleanupError: MaybeMissing<WireText>) -> Self { Self::V1(N_16_T_McpProbeResult_V1 { f_ok: crate::wire::LiteralBool::<false>, f_stage, f_message, f_durationMs, f_closeConfirmed, f_cleanupError }) }
}
pub type T_McpOAuthAttemptId = crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId;
crate::wire_choices!(N_21_T_McpOAuthAttemptView_f_phase, V0 => "starting", V1 => "waiting-browser", V2 => "exchanging", V3 => "committing", V4 => "authorized", V5 => "cancelled", V6 => "failed");
crate::named_wire_record!(T_McpOAuthAttemptView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_McpOAuthAttemptId,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_21_T_McpOAuthAttemptView_f_phase,
    #[serde(rename = "authorizationUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_authorizationUrl: MaybeMissing<WireText>,
    #[serde(rename = "lastError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastError: MaybeMissing<WireText>,
});
