#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MockLlmBehavior {
    #[serde(rename = "connection_reset")] V_connection_reset,
    #[serde(rename = "stream_disconnect")] V_stream_disconnect,
    #[serde(rename = "empty")] V_empty,
    #[serde(rename = "empty_body")] V_empty_body,
    #[serde(rename = "stream_eof")] V_stream_eof,
    #[serde(rename = "partial_eof")] V_partial_eof,
    #[serde(rename = "partial_disconnect")] V_partial_disconnect,
    #[serde(rename = "stall")] V_stall,
    #[serde(rename = "malformed_json")] V_malformed_json,
    #[serde(rename = "malformed_event")] V_malformed_event,
    #[serde(rename = "wrong_content_type")] V_wrong_content_type,
    #[serde(rename = "rate_limit")] V_rate_limit,
    #[serde(rename = "server_error")] V_server_error,
    #[serde(rename = "service_unavailable")] V_service_unavailable,
    #[serde(rename = "auth_error")] V_auth_error,
    #[serde(rename = "invalid_request")] V_invalid_request,
    #[serde(rename = "context_overflow")] V_context_overflow,
    #[serde(rename = "quota_exceeded")] V_quota_exceeded,
    #[serde(rename = "success")] V_success,
    #[serde(rename = "reasoning_success")] V_reasoning_success,
    #[serde(rename = "tool_call_success")] V_tool_call_success,
    #[serde(rename = "max_tokens")] V_max_tokens,
    #[serde(rename = "slow_success")] V_slow_success,
    #[serde(rename = "random")] V_random,
}
impl T_MockLlmBehavior {
    pub const ALL: &'static [Self] = &[Self::V_connection_reset, Self::V_stream_disconnect, Self::V_empty, Self::V_empty_body, Self::V_stream_eof, Self::V_partial_eof, Self::V_partial_disconnect, Self::V_stall, Self::V_malformed_json, Self::V_malformed_event, Self::V_wrong_content_type, Self::V_rate_limit, Self::V_server_error, Self::V_service_unavailable, Self::V_auth_error, Self::V_invalid_request, Self::V_context_overflow, Self::V_quota_exceeded, Self::V_success, Self::V_reasoning_success, Self::V_tool_call_success, Self::V_max_tokens, Self::V_slow_success, Self::V_random];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_connection_reset => "connection_reset",
            Self::V_stream_disconnect => "stream_disconnect",
            Self::V_empty => "empty",
            Self::V_empty_body => "empty_body",
            Self::V_stream_eof => "stream_eof",
            Self::V_partial_eof => "partial_eof",
            Self::V_partial_disconnect => "partial_disconnect",
            Self::V_stall => "stall",
            Self::V_malformed_json => "malformed_json",
            Self::V_malformed_event => "malformed_event",
            Self::V_wrong_content_type => "wrong_content_type",
            Self::V_rate_limit => "rate_limit",
            Self::V_server_error => "server_error",
            Self::V_service_unavailable => "service_unavailable",
            Self::V_auth_error => "auth_error",
            Self::V_invalid_request => "invalid_request",
            Self::V_context_overflow => "context_overflow",
            Self::V_quota_exceeded => "quota_exceeded",
            Self::V_success => "success",
            Self::V_reasoning_success => "reasoning_success",
            Self::V_tool_call_success => "tool_call_success",
            Self::V_max_tokens => "max_tokens",
            Self::V_slow_success => "slow_success",
            Self::V_random => "random",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MockLlmRequestOutcome {
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "reset")] V_reset,
    #[serde(rename = "stalled")] V_stalled,
    #[serde(rename = "client_closed")] V_client_closed,
    #[serde(rename = "server_error")] V_server_error,
}
impl T_MockLlmRequestOutcome {
    pub const ALL: &'static [Self] = &[Self::V_completed, Self::V_reset, Self::V_stalled, Self::V_client_closed, Self::V_server_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_completed => "completed",
            Self::V_reset => "reset",
            Self::V_stalled => "stalled",
            Self::V_client_closed => "client_closed",
            Self::V_server_error => "server_error",
        }
    }
}
