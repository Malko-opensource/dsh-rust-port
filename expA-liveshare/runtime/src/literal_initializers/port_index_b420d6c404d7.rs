#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("terminals"),
D::Text("tools"),
D::Text("systemPrompt"),
D::Text("workingDirectory")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SESSION_STATUS_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("oneOf", D::Array(&[D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("kind", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("running"))]))]))]),
D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("kind", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("exited"))])),
("exitCode", D::Object(&[("required", D::Bool(true)),
("oneOf", D::Array(&[D::Object(&[("type", D::Text("integer"))]),
D::Object(&[("type", D::Text("null"))])]))])),
("signal", D::Object(&[("required", D::Bool(true)),
("oneOf", D::Array(&[D::Object(&[("type", D::Text("string"))]),
D::Object(&[("type", D::Text("null"))])]))]))]))])]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_BACKGROUND_JOB_OUTPUT_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("kind", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("background"))])),
("jobId", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
