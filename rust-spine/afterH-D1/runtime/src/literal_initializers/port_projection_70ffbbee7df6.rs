#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_emptyView() -> Value {
    const LITERAL: D = D::Object(&[("active", D::Array(&[])),
("settled", D::Array(&[]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
