#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_OWNED_PROCESS_EVENTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("SIGTERM"),
D::Text("SIGINT"),
D::Text("unhandledRejection")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
