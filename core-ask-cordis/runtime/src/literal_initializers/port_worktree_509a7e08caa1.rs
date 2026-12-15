#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EMPTY() -> Value {
    const LITERAL: D = D::Object(&[("request", D::Null),
("created", D::Null),
("locked", D::Bool(false)),
("stepped", D::Bool(false)),
("restoring", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
