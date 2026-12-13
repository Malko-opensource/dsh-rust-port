#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_RUNTIME_EXTENSIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text(".js"),
D::Text(".mjs"),
D::Text(".cjs")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
