#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("agentTeams"),
D::Text("subagents"),
D::Text("tools"),
D::Text("systemPrompt"),
D::Text("agents")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_REMOVED_CONFIG_KEYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("interrupt"),
D::Text("freshProvider"),
D::Text("forkProvider")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TASK_VIEW_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("revision", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("subject", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("description", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("status", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("enum", D::Array(&[D::Text("pending"),
D::Text("in_progress"),
D::Text("completed"),
D::Text("deleted")]))])),
("owner", D::Object(&[("type", D::Text("string"))])),
("blockedBy", D::Object(&[("type", D::Text("array")),
("required", D::Bool(true)),
("items", D::Object(&[("type", D::Text("string"))]))])),
("writeScopes", D::Object(&[("type", D::Text("array")),
("required", D::Bool(true)),
("items", D::Object(&[("type", D::Text("string"))]))])),
("ready", D::Object(&[("type", D::Text("boolean")),
("required", D::Bool(true))])),
("writeScopeWarnings", D::Object(&[("type", D::Text("array")),
("required", D::Bool(true)),
("items", D::Object(&[("type", D::Text("string"))]))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TEAM_TOOL_NAMES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("team_task_create"),
D::Text("team_task_list"),
D::Text("team_task_get"),
D::Text("team_task_update")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
