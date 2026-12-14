#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_LlmRetryEventData_V0_f_mode, V0 => "normal");
crate::named_wire_record!(N_19_T_LlmRetryEventData_V0 {
    #[serde(rename = "retryId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryId: crate::brands::port_brand_82c6edbf2c0f::T_RetryId,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: WireNumber,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_27_N_19_T_LlmRetryEventData_V0_f_mode,
    #[serde(rename = "policyKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_policyKey: WireText,
    #[serde(rename = "retry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retry: WireNumber,
    #[serde(rename = "maxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetries: WireNumber,
    #[serde(rename = "delayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delayMs: WireNumber,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: crate::wire_records::port_types_bc0471a62bde::T_LlmFailure,
});
crate::wire_choices!(N_27_N_19_T_LlmRetryEventData_V1_f_mode, V0 => "always");
crate::named_wire_record!(N_19_T_LlmRetryEventData_V1 {
    #[serde(rename = "retryId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryId: crate::brands::port_brand_82c6edbf2c0f::T_RetryId,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: WireNumber,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_27_N_19_T_LlmRetryEventData_V1_f_mode,
    #[serde(rename = "policyKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_policyKey: WireText,
    #[serde(rename = "retry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retry: WireNumber,
    #[serde(rename = "delayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delayMs: WireNumber,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: crate::wire_records::port_types_bc0471a62bde::T_LlmFailure,
});
crate::tagged_wire_union!(T_LlmRetryEventData, "mode",
    V0(N_19_T_LlmRetryEventData_V0) => ["normal"],
    V1(N_19_T_LlmRetryEventData_V1) => ["always"],
);
impl T_LlmRetryEventData {
    pub fn from_normal(f_retryId: crate::brands::port_brand_82c6edbf2c0f::T_RetryId, f_turn: WireNumber, f_step: WireNumber, f_provider: WireText, f_policyKey: WireText, f_retry: WireNumber, f_maxRetries: WireNumber, f_delayMs: WireNumber, f_failure: crate::wire_records::port_types_bc0471a62bde::T_LlmFailure) -> Self { Self::V0(N_19_T_LlmRetryEventData_V0 { f_retryId, f_turn, f_step, f_provider, f_mode: N_27_N_19_T_LlmRetryEventData_V0_f_mode::V0, f_policyKey, f_retry, f_maxRetries, f_delayMs, f_failure }) }
    pub fn from_always(f_retryId: crate::brands::port_brand_82c6edbf2c0f::T_RetryId, f_turn: WireNumber, f_step: WireNumber, f_provider: WireText, f_policyKey: WireText, f_retry: WireNumber, f_delayMs: WireNumber, f_failure: crate::wire_records::port_types_bc0471a62bde::T_LlmFailure) -> Self { Self::V1(N_19_T_LlmRetryEventData_V1 { f_retryId, f_turn, f_step, f_provider, f_mode: N_27_N_19_T_LlmRetryEventData_V1_f_mode::V0, f_policyKey, f_retry, f_delayMs, f_failure }) }
}
crate::named_wire_record!(T_LlmRetryStartedEventData {
    #[serde(rename = "retryId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryId: crate::brands::port_brand_82c6edbf2c0f::T_RetryId,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: WireNumber,
    #[serde(rename = "retry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retry: WireNumber,
});
pub type T_SessionEvent_f15a5894d60c = T_LlmRetryEventData;
pub type T_SessionEvent_9bdf686c900c = T_LlmRetryStartedEventData;

pub fn event_SessionEvent_f15a5894d60c(payload: &T_SessionEvent_f15a5894d60c) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![108, 108, 109, 47, 114, 101, 116, 114, 121]), payload)
}

pub fn event_SessionEvent_9bdf686c900c(payload: &T_SessionEvent_9bdf686c900c) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![108, 108, 109, 47, 114, 101, 116, 114, 121, 45, 115, 116, 97, 114, 116, 101, 100]), payload)
}
pub use crate::brands::port_brand_82c6edbf2c0f::T_RetryId as T_RetryId;
