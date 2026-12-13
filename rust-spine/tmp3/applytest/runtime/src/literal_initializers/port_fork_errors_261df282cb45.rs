#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LIVESHARE_FORK_DENIED_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("FORK_LIMITS_UNINSTALLED"),
D::Text("FORK_CHILD_UNKNOWN"),
D::Text("FORK_CHILD_MISMATCH"),
D::Text("FORK_TOOL_NOT_PERMITTED"),
D::Text("FORK_PATHS_UNKNOWN")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
