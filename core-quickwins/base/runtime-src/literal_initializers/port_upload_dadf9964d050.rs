#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_NDJSON_HEADERS() -> Value {
    const LITERAL: D = D::Object(&[("content-type", D::Text("application/x-ndjson; charset=utf-8")),
("cache-control", D::Text("no-store, no-transform")),
("x-content-type-options", D::Text("nosniff"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
