#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ANNOTATION_KEYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("description"),
D::Text("title"),
D::Text("default"),
D::Text("examples")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
