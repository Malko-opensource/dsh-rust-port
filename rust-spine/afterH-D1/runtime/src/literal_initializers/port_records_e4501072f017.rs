#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_statuses() -> Value {
    const LITERAL: D = D::Array(&[D::Text("pending"),
D::Text("active"),
D::Text("paused"),
D::Text("blocked"),
D::Text("done"),
D::Text("retired")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_priorities() -> Value {
    const LITERAL: D = D::Array(&[D::Text("P0"),
D::Text("P1"),
D::Text("P2"),
D::Text("P3")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
