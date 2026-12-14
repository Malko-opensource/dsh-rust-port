#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MODEL_MODALITIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("text"),
D::Text("image")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
