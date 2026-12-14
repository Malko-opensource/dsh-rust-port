#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SANDBOX_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("read-only"),
D::Text("workspace-write"),
D::Text("danger-full-access")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
