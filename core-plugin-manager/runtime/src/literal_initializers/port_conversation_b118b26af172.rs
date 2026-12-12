#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_IMPORTED_MODEL_SOURCE() -> Value {
    const LITERAL: D = D::Object(&[("provider", D::Text("deepseek-chat-export")),
("model", D::Text("deepseek-chat-export"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
