#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("textToSpeech"),
D::Text("deepseekAuth")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ACCEPTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("account"),
D::Text("api-key")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ORDER() -> Value {
    const LITERAL: D = D::Array(&[D::Text("account"),
D::Text("api-key")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VOICES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("stella"),
D::Text("tide")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
