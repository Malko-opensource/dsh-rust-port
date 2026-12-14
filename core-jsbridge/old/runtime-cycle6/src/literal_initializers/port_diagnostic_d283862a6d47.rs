#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MCP_LOCAL_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("MCP_CONNECTION_CLOSED"),
D::Text("MCP_TIMEOUT"),
D::Text("MCP_CREDENTIALS_UNAVAILABLE"),
D::Text("MCP_CREDENTIAL_NOT_FOUND"),
D::Text("MCP_INSTRUCTIONS_TOO_LARGE"),
D::Text("MCP_TOOL_REGISTRATION_FAILED"),
D::Text("MCP_AUTHORIZATION_REQUIRED"),
D::Text("MCP_OAUTH_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MCP_TOOL_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("MCP_TOOL_ERROR"),
D::Text("MCP_UNSUPPORTED_TASK_EXECUTION"),
D::Text("MCP_INVALID_RESULT"),
D::Text("MCP_CONNECTION_CLOSED"),
D::Text("MCP_TIMEOUT"),
D::Text("MCP_SERVER_UNAVAILABLE"),
D::Text("MCP_REQUEST_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
