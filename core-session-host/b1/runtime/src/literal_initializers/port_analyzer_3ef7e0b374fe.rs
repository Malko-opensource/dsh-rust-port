#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EMPTY_DOCUMENTATION() -> Value {
    const LITERAL: D = D::Object(&[("tags", D::Array(&[]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
