#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SESSION_CREATE_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("cwd", D::Object(&[("type", D::Text("string"))])),
("agentPreset", D::Object(&[("type", D::Text("string"))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DELIVERY_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("scheduledAt", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("deliveredAt", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("targetSessionId", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_NOT_FOUND_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("code", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("schedule_not_found"))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DELETED_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("deleted", D::Object(&[("type", D::Text("boolean")),
("required", D::Bool(true)),
("const", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONFLICT_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("code", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("const", D::Text("schedule_conflict"))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CALLER_ERRORS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("subagent_session"),
D::Text("internal_error")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TARGET_CHOICES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("this_session"),
D::Text("new_once"),
D::Text("new")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PATCH_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("title"),
D::Text("prompt"),
D::Text("rrule"),
D::Text("target"),
D::Text("active")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
