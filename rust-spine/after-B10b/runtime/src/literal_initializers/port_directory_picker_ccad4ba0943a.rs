#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BROWSE_FAILURE_CODES() -> Value {
    const LITERAL: D = D::Object(&[("directory-unreadable", D::Text("directory-picker/unreadable")),
("directory-exists", D::Text("directory-picker/exists")),
("directory-create-failed", D::Text("directory-picker/create-failed"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
