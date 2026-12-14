#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_INSPECT_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("INSPECT_PROVIDER_NOT_FOUND"),
D::Text("INSPECT_METHOD_NOT_FOUND"),
D::Text("INSPECT_TARGET_NOT_FOUND"),
D::Text("INSPECT_INVALID_INPUT"),
D::Text("INSPECT_INVALID_OUTPUT"),
D::Text("INSPECT_CLIENT_UNAVAILABLE"),
D::Text("INSPECT_TIMEOUT"),
D::Text("INSPECT_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
