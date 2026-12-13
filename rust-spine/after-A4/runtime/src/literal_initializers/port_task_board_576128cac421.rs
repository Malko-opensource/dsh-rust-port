#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_TASK_GRAPH_ERROR_CODES() -> Value {
    const LITERAL: D = D::Object(&[("missing", D::Text("TEAM_TASK_NOT_FOUND")),
("duplicate", D::Text("TEAM_INVALID_ARGUMENT")),
("cycle", D::Text("TEAM_TASK_DEPENDENCY_CYCLE"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
