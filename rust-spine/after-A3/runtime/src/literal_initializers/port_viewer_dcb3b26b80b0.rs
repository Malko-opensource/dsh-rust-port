#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_QUALIFIERS() -> Value {
    const LITERAL: D = D::Object(&[("review-requested", D::Text("review-requested:@me")),
("authored", D::Text("author:@me")),
("involved", D::Text("involves:@me -author:@me -review-requested:@me"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
