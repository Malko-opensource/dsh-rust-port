#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_OUTCOMES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("allowed-once"),
D::Text("rejected"),
D::Text("cancelled"),
D::Text("unavailable")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_APPROVAL_POLICIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("ask"),
D::Text("never")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_POLICY_NOTICE_NAMES() -> Value {
    const LITERAL: D = D::Object(&[("ask", D::Text("ask the user for approval")),
("never", D::Text("never ask the user for approval"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
