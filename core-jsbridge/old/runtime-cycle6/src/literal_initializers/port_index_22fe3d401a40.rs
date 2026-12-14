#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CONTENT_VALUE_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("array")),
("items", D::Object(&[("type", D::Text("json"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
