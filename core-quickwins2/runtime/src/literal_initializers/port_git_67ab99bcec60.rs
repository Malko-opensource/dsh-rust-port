#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_GIT_PREFIX() -> Value {
    const LITERAL: D = D::Array(&[D::Text("--no-optional-locks"),
D::Text("-c"),
D::Text("core.hooksPath=/dev/null"),
D::Text("-c"),
D::Text("core.fsmonitor=false")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
