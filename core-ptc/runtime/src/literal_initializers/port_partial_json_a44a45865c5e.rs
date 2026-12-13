#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SIMPLE_ESCAPES() -> Value {
    const LITERAL: D = D::Object(&[("\"", D::Text("\"")),
("\\", D::Text("\\")),
("/", D::Text("/")),
("b", D::Text("\u{8}")),
("f", D::Text("\u{c}")),
("n", D::Text("\u{a}")),
("r", D::Text("\u{d}")),
("t", D::Text("\u{9}"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
