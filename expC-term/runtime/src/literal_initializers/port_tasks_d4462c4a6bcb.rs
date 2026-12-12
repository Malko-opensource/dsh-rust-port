#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_progressStates() -> Value {
    const LITERAL: D = D::Array(&[D::Text("done"),
D::Text("active"),
D::Text("pending"),
D::Text("blocked")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
