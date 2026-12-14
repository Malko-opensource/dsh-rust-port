#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ENV_OVERRIDES() -> Value {
    const LITERAL: D = D::Object(&[("NO_COLOR", D::Text("1")),
("TERM", D::Text("dumb")),
("PAGER", D::Text("cat")),
("GIT_PAGER", D::Text("cat"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
