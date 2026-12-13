#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpLocalErrorCode {
    #[serde(rename = "MCP_CONNECTION_CLOSED")] V_MCP_CONNECTION_CLOSED,
    #[serde(rename = "MCP_TIMEOUT")] V_MCP_TIMEOUT,
    #[serde(rename = "MCP_CREDENTIALS_UNAVAILABLE")] V_MCP_CREDENTIALS_UNAVAILABLE,
    #[serde(rename = "MCP_CREDENTIAL_NOT_FOUND")] V_MCP_CREDENTIAL_NOT_FOUND,
    #[serde(rename = "MCP_INSTRUCTIONS_TOO_LARGE")] V_MCP_INSTRUCTIONS_TOO_LARGE,
    #[serde(rename = "MCP_TOOL_REGISTRATION_FAILED")] V_MCP_TOOL_REGISTRATION_FAILED,
    #[serde(rename = "MCP_AUTHORIZATION_REQUIRED")] V_MCP_AUTHORIZATION_REQUIRED,
    #[serde(rename = "MCP_OAUTH_FAILED")] V_MCP_OAUTH_FAILED,
}
impl T_McpLocalErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_MCP_CONNECTION_CLOSED, Self::V_MCP_TIMEOUT, Self::V_MCP_CREDENTIALS_UNAVAILABLE, Self::V_MCP_CREDENTIAL_NOT_FOUND, Self::V_MCP_INSTRUCTIONS_TOO_LARGE, Self::V_MCP_TOOL_REGISTRATION_FAILED, Self::V_MCP_AUTHORIZATION_REQUIRED, Self::V_MCP_OAUTH_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_MCP_CONNECTION_CLOSED => "MCP_CONNECTION_CLOSED",
            Self::V_MCP_TIMEOUT => "MCP_TIMEOUT",
            Self::V_MCP_CREDENTIALS_UNAVAILABLE => "MCP_CREDENTIALS_UNAVAILABLE",
            Self::V_MCP_CREDENTIAL_NOT_FOUND => "MCP_CREDENTIAL_NOT_FOUND",
            Self::V_MCP_INSTRUCTIONS_TOO_LARGE => "MCP_INSTRUCTIONS_TOO_LARGE",
            Self::V_MCP_TOOL_REGISTRATION_FAILED => "MCP_TOOL_REGISTRATION_FAILED",
            Self::V_MCP_AUTHORIZATION_REQUIRED => "MCP_AUTHORIZATION_REQUIRED",
            Self::V_MCP_OAUTH_FAILED => "MCP_OAUTH_FAILED",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpToolErrorCode {
    #[serde(rename = "MCP_TOOL_ERROR")] V_MCP_TOOL_ERROR,
    #[serde(rename = "MCP_UNSUPPORTED_TASK_EXECUTION")] V_MCP_UNSUPPORTED_TASK_EXECUTION,
    #[serde(rename = "MCP_INVALID_RESULT")] V_MCP_INVALID_RESULT,
    #[serde(rename = "MCP_CONNECTION_CLOSED")] V_MCP_CONNECTION_CLOSED,
    #[serde(rename = "MCP_TIMEOUT")] V_MCP_TIMEOUT,
    #[serde(rename = "MCP_SERVER_UNAVAILABLE")] V_MCP_SERVER_UNAVAILABLE,
    #[serde(rename = "MCP_REQUEST_FAILED")] V_MCP_REQUEST_FAILED,
}
impl T_McpToolErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_MCP_TOOL_ERROR, Self::V_MCP_UNSUPPORTED_TASK_EXECUTION, Self::V_MCP_INVALID_RESULT, Self::V_MCP_CONNECTION_CLOSED, Self::V_MCP_TIMEOUT, Self::V_MCP_SERVER_UNAVAILABLE, Self::V_MCP_REQUEST_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_MCP_TOOL_ERROR => "MCP_TOOL_ERROR",
            Self::V_MCP_UNSUPPORTED_TASK_EXECUTION => "MCP_UNSUPPORTED_TASK_EXECUTION",
            Self::V_MCP_INVALID_RESULT => "MCP_INVALID_RESULT",
            Self::V_MCP_CONNECTION_CLOSED => "MCP_CONNECTION_CLOSED",
            Self::V_MCP_TIMEOUT => "MCP_TIMEOUT",
            Self::V_MCP_SERVER_UNAVAILABLE => "MCP_SERVER_UNAVAILABLE",
            Self::V_MCP_REQUEST_FAILED => "MCP_REQUEST_FAILED",
        }
    }
}
