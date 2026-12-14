#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("workflowEngine"),
D::Text("subagents"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RALPH_META() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("ralph-loop")),
("description", D::Text("Iterate toward one objective with a fresh child and bounded structured handoff per round.")),
("phases", D::Array(&[D::Object(&[("title", D::Text("Fresh-agent rounds")),
("detail", D::Text("One clean child context per Ralph round."))])]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RALPH_OUTPUT_PROPERTIES() -> Value {
    const LITERAL: D = D::Object(&[("runId", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))])),
("agentsStarted", D::Object(&[("type", D::Text("integer")),
("required", D::Bool(true))])),
("result", D::Object(&[("type", D::Text("json")),
("required", D::Bool(true))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
