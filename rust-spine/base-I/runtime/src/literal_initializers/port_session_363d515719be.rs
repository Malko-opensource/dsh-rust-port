#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_NO_LINES() -> Value {
    const LITERAL: D = D::Object(&[("lines", D::Array(&[])),
("truncated", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
