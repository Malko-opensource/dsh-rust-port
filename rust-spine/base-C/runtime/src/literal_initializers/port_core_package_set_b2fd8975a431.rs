#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DESKTOP_HOST_RUNTIME_FILES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("lib/index.js"),
D::Text("lib/cli.js")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
