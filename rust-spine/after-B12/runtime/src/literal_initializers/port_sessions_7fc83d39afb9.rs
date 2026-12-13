#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DEFAULT_TEST_RETAIN() -> Value {
    const LITERAL: D = D::Object(&[("source", D::Text("testFixture")),
("facets", D::Object(&[("conversation", D::Bool(true))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
