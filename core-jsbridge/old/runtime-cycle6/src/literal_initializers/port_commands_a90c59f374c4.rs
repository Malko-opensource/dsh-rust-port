#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BUILTIN_ORDER() -> Value {
    const LITERAL: D = D::Array(&[D::Text("stop"),
D::Text("clear"),
D::Text("new"),
D::Text("status"),
D::Text("help")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
