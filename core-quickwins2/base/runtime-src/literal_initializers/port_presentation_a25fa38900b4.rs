#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CHECK() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("check"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONNECT() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("connect"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
