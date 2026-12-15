#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MOCK_LLM_BEHAVIORS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("connection_reset"),
D::Text("stream_disconnect"),
D::Text("empty"),
D::Text("empty_body"),
D::Text("stream_eof"),
D::Text("partial_eof"),
D::Text("partial_disconnect"),
D::Text("stall"),
D::Text("malformed_json"),
D::Text("malformed_event"),
D::Text("wrong_content_type"),
D::Text("rate_limit"),
D::Text("server_error"),
D::Text("service_unavailable"),
D::Text("auth_error"),
D::Text("invalid_request"),
D::Text("context_overflow"),
D::Text("quota_exceeded"),
D::Text("success"),
D::Text("reasoning_success"),
D::Text("tool_call_success"),
D::Text("max_tokens"),
D::Text("slow_success"),
D::Text("random")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
