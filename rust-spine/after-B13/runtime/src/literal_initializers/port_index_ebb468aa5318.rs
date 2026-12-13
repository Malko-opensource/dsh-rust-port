#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("commands"),
D::Text("connection")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_REQUESTED() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("success")),
("text", D::Text("Session log download requested."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
