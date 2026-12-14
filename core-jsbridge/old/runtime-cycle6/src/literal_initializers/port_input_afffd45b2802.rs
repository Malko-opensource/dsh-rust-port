#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_languages() -> Value {
    const LITERAL: D = D::Array(&[D::Text("auto"),
D::Text("zh"),
D::Text("en"),
D::Text("yue"),
D::Text("ja"),
D::Text("ko")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
