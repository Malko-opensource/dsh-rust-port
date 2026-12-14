#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_AUTO_PRESET_SPEC() -> Value {
    const LITERAL: D = D::Object(&[("sandbox", D::Text("danger-full-access")),
("approval", D::Text("ask"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EMPTY_KNOBS() -> Value {
    const LITERAL: D = D::Object(&[("preset", D::Null),
("sandbox", D::Null),
("approval", D::Null)]);
    crate::data_values::instantiate_literal(&LITERAL)
}
