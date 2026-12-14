#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_UNSUPPORTED_VIEWER() -> Value {
    const LITERAL: D = D::Object(&[("code", D::Text("unsupported")),
("message", D::Text("This provider does not read viewer lists"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
