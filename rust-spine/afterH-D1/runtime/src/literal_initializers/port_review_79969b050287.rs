#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EVENTS() -> Value {
    const LITERAL: D = D::Object(&[("comment", D::Text("COMMENT")),
("approve", D::Text("APPROVE")),
("request-changes", D::Text("REQUEST_CHANGES"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
