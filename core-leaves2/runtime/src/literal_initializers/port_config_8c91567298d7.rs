#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DEFAULT_PROJECT_ROOT_MARKERS() -> Value {
    const LITERAL: D = D::Array(&[D::Text(".git")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DEFAULT_INSTRUCTION_FILE_CANDIDATES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("AGENTS.md"),
D::Text("CLAUDE.md")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DEFAULT_LOCAL_INSTRUCTION_FILE_CANDIDATES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("AGENTS.local.md"),
D::Text("CLAUDE.local.md")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
