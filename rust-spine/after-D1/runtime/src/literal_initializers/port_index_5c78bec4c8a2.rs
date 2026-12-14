#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("jobs"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PUBLIC_JOB_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("kind", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("label", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("status", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("enum", D::Array(&[D::Text("running"),
D::Text("stopping"),
D::Text("completed"),
D::Text("killed"),
D::Text("failed")]))])),
("detail", D::Object(&[("type", D::Text("string"))])),
("startedAt", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("finishedAt", D::Object(&[("type", D::Text("integer"))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
