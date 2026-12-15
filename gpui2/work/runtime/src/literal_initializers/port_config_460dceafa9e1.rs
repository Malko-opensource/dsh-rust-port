#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLAUDE_EVENTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("SessionStart"),
D::Text("UserPromptSubmit"),
D::Text("PreToolUse"),
D::Text("PostToolUse"),
D::Text("Stop"),
D::Text("SubagentStart"),
D::Text("SubagentStop")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
