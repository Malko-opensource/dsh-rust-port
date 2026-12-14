#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("sessionProjections")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_STATUSES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("pending"),
D::Text("in_progress"),
D::Text("completed")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
