#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_GAP() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("text")),
("text", D::Text("\u{a}\u{a}[...]\u{a}\u{a}"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
