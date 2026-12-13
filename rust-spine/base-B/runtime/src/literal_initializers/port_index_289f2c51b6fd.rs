#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PTC_RUNTIME_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("PTC_RUNTIME_UNAVAILABLE"),
D::Text("PTC_RUNTIME_CONFLICT"),
D::Text("PTC_RUNTIME_INVALID_ARGUMENT")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
