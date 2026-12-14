#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REVIEW_VERDICTS() -> Value {
    const LITERAL: D = D::Object(&[("REVIEWED", D::Text("commented")),
("REQUESTED_CHANGES", D::Text("changes-requested")),
("APPROVED", D::Text("approved")),
("UNAPPROVED", D::Text("dismissed"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
