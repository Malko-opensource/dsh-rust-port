#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_HEADERS() -> Value {
    const LITERAL: D = D::Object(&[("cache-control", D::Text("no-store")),
("referrer-policy", D::Text("no-referrer")),
("x-content-type-options", D::Text("nosniff")),
("content-security-policy", D::Text("default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
