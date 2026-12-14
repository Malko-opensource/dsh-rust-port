#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ESCALATION_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("sandbox_permissions"),
D::Text("justification")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PROGRAM_TOOL_PRESENTATION() -> Value {
    const LITERAL: D = D::Object(&[("title", D::Text("Computer use program")),
("annotations", D::Object(&[("readOnlyHint", D::Bool(false)),
("destructiveHint", D::Bool(true)),
("idempotentHint", D::Bool(false)),
("openWorldHint", D::Bool(true))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
