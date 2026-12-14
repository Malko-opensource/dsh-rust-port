#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("systemPrompt"),
D::Text("sessionProjections"),
D::Text("webApp")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ADMITS_NOTHING() -> Value {
    const LITERAL: D = D::Object(&[("source", D::Null),
("web", D::Null)]);
    crate::data_values::instantiate_literal(&LITERAL)
}
