#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REFUSAL_CODES() -> Value {
    const LITERAL: D = D::Object(&[("fork-ceiling-uninstalled", D::Text("FORK_LIMITS_UNINSTALLED")),
("fork-tool-not-permitted", D::Text("FORK_TOOL_NOT_PERMITTED")),
("fork-child-mismatch", D::Text("FORK_CHILD_MISMATCH")),
("fork-paths-unknown", D::Text("FORK_PATHS_UNKNOWN"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
