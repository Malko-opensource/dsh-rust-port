#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PLATFORMS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("win32"),
D::Text("darwin"),
D::Text("linux")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
