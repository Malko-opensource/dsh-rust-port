#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CODEX_EVENTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("PreToolUse"),
D::Text("PostToolUse"),
D::Text("SessionStart"),
D::Text("UserPromptSubmit"),
D::Text("Stop")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
