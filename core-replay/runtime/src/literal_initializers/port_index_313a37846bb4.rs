#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REMINDER_SOURCE() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("repeat-tool-reminder"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
