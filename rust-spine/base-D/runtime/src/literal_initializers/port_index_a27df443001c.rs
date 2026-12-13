#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("worktrees")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ENTERED_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("path", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("branch", D::Object(&[("type", D::Text("string"))])),
("baseCommit", D::Object(&[("type", D::Text("string"))])),
("repositoryRoot", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("created", D::Object(&[("type", D::Text("boolean")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EXITED_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("path", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("branch", D::Object(&[("type", D::Text("string"))])),
("baseCommit", D::Object(&[("type", D::Text("string"))])),
("repositoryRoot", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
