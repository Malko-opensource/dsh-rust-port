#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MECHANISMS() -> Value {
    const LITERAL: D = D::Object(&[("authenticated-transport", D::Array(&[D::Text("transport")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
