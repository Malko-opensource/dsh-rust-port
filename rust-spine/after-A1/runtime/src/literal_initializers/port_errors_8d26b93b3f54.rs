#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CODE_RUN_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("CODE_RUN_FAILED"),
D::Text("CODE_RUN_UNAVAILABLE")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
