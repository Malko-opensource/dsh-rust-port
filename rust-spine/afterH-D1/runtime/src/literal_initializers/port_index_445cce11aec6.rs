#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SANDBOX_PREPARATION_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("SANDBOX_PREPARATION_FAILED"),
D::Text("SANDBOX_INVALID_TEMP_ROOT")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
