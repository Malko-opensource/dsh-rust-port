#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_RUNNER_CONTROL_ENV_PREFIXES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("NODE_"),
D::Text("TSX_")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
