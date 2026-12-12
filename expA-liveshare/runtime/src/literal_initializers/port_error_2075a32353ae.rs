#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_OFFICE_TOOL_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("OFFICE_UNAVAILABLE"),
D::Text("OFFICE_BUSY"),
D::Text("OFFICE_INPUT_TOO_LARGE"),
D::Text("OFFICE_OUTPUT_TOO_LARGE"),
D::Text("OFFICE_INVALID_DOCUMENT"),
D::Text("OFFICE_UNSUPPORTED_FORMAT"),
D::Text("OFFICE_INVALID_REQUEST"),
D::Text("OFFICE_INVALID_OUTPUT"),
D::Text("OFFICE_TIMEOUT"),
D::Text("OFFICE_SOURCE_CHANGED"),
D::Text("OFFICE_CONVERSION_FAILED"),
D::Text("OFFICE_UNSUPPORTED_REMOTE_WORKSPACE"),
D::Text("MODEL_DOES_NOT_SUPPORT_IMAGES")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_OFFICE_KIT_FAILURE_CODES() -> Value {
    const LITERAL: D = D::Object(&[("unavailable", D::Text("OFFICE_UNAVAILABLE")),
("busy", D::Text("OFFICE_BUSY")),
("input-too-large", D::Text("OFFICE_INPUT_TOO_LARGE")),
("output-too-large", D::Text("OFFICE_OUTPUT_TOO_LARGE")),
("invalid-document", D::Text("OFFICE_INVALID_DOCUMENT")),
("unsupported-format", D::Text("OFFICE_UNSUPPORTED_FORMAT")),
("invalid-request", D::Text("OFFICE_INVALID_REQUEST")),
("invalid-output", D::Text("OFFICE_INVALID_OUTPUT")),
("timeout", D::Text("OFFICE_TIMEOUT")),
("source-changed", D::Text("OFFICE_SOURCE_CHANGED")),
("failed", D::Text("OFFICE_CONVERSION_FAILED"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
