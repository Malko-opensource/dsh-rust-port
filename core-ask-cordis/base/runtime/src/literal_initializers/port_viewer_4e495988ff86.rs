#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_UNSEARCHABLE() -> Value {
    const LITERAL: D = D::Object(&[("code", D::Text("not-found")),
("message", D::Text("the project path cannot be searched"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
