#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("lsp"),
D::Text("systemPrompt"),
D::Text("workingDirectory")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_LSP_POSITION_OUTPUT_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("line", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("character", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
