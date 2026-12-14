#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BASE_HEADERS() -> Value {
    const LITERAL: D = D::Object(&[("X-Content-Type-Options", D::Text("nosniff")),
("Content-Security-Policy", D::Text("sandbox; default-src 'none'"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
