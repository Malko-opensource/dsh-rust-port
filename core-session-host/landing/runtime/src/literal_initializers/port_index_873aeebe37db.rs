#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FEEDBACK_CATEGORIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("task-result"),
D::Text("instruction-following"),
D::Text("product-interaction"),
D::Text("service-stability"),
D::Text("resource-cost"),
D::Text("security-privacy-permission"),
D::Text("other")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("commands")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
