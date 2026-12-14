#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLASSES() -> Value {
    const LITERAL: D = D::Object(&[("alnum", D::Text("a-zA-Z0-9")),
("alpha", D::Text("a-zA-Z")),
("blank", D::Text(" \\t")),
("cntrl", D::Text("\\x00-\\x1f\\x7f")),
("digit", D::Text("0-9")),
("graph", D::Text("\\x21-\\x7e")),
("lower", D::Text("a-z")),
("print", D::Text("\\x20-\\x7e")),
("punct", D::Text("\\x21-\\x2f\\x3a-\\x40\\x5b-\\x60\\x7b-\\x7e")),
("space", D::Text("\\t-\\r ")),
("upper", D::Text("A-Z")),
("xdigit", D::Text("0-9a-fA-F"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
