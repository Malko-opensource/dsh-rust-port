#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("agents"),
D::Text("sessions"),
D::Text("sessionProjections"),
D::Text("tools"),
D::Text("llm"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
