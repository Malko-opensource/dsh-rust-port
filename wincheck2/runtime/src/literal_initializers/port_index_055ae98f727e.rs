#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("shell"),
D::Text("agents"),
D::Text("workingDirectory")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONTEXT_SOURCE() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("hooks-claude-code"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
