#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SUBPROCESS_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("SUBPROCESS_INVALID_ARGV"),
D::Text("SUBPROCESS_EXECUTABLE_NOT_FOUND"),
D::Text("SUBPROCESS_SPAWN_NOT_FOUND"),
D::Text("SUBPROCESS_SPAWN_FAILED"),
D::Text("SUBPROCESS_RUNNER_FAILED"),
D::Text("SUBPROCESS_RUNNER_IPC_FAILED"),
D::Text("SUBPROCESS_PTY_UNAVAILABLE")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
