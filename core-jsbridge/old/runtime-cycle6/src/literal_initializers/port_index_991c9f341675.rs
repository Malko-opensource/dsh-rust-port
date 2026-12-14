#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("approval"),
D::Text("llm"),
D::Text("permissionPresets"),
D::Text("sessions"),
D::Text("tools"),
D::Text("workingDirectory")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
