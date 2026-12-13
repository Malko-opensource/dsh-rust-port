#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DESCRIPTOR_BASE_KEYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("version"),
D::Text("mode"),
D::Text("provider"),
D::Text("label")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
