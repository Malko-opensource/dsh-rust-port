#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("shell"),
D::Text("systemPrompt"),
D::Text("shellEnv"),
D::Text("workingDirectory")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_BACKGROUND_OUTPUT_PROPERTIES() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("background"))])),
("jobId", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("cwd", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
