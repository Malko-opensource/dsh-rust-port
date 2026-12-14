#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BUSY_ENTER_BEHAVIORS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("queue"),
D::Text("steer")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
