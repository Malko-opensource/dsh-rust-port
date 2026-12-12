#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FILTERS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("review-requested"),
D::Text("authored"),
D::Text("involved")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EMPTY_LIST() -> Value {
    const LITERAL: D = D::Object(&[("items", D::Null),
("total", D::Number(f64::from_bits(0x0000000000000000))),
("fetchedAt", D::Null),
("failure", D::Null)]);
    crate::data_values::instantiate_literal(&LITERAL)
}
