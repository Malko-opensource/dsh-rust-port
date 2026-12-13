#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LISTED_MODALITIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("text"),
D::Text("image")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_BADGE_TONES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("neutral"),
D::Text("info"),
D::Text("success"),
D::Text("warning")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
