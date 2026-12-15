#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("agents"),
D::Text("goals"),
D::Text("tools"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_UPDATE_ACTIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("edit"),
D::Text("pause"),
D::Text("resume"),
D::Text("complete"),
D::Text("blocked")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_GOAL_VALUE_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("oneOf", D::Array(&[D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("goal", D::Object(&[("type", D::Text("null")),
("required", D::Bool(true))]))]))]),
D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("goal", D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("required", D::Bool(true)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("revision", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("objective", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("phase", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("enum", D::Array(&[D::Text("active"),
D::Text("paused"),
D::Text("blocked"),
D::Text("complete")]))])),
("roundsStarted", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("maxGoalRounds", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("blockedReason", D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("code", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("message", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]))]))]))])),
("activation", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("enum", D::Array(&[D::Text("armed"),
D::Text("disarmed")]))]))]))])]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
