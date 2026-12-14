#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_INVOCATION() -> Value {
    const LITERAL: D = D::Object(&[("modelInvocable", D::Bool(true)),
("userInvocable", D::Bool(true))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("skills")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
