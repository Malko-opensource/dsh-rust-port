#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_EMPTY() -> Value {
    const LITERAL: D = D::Object(&[("admitted", D::Bool(false)),
("failedAttempt", D::Bool(false)),
("ending", D::Null)]);
    crate::data_values::instantiate_literal(&LITERAL)
}
