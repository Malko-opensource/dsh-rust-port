#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SANDBOX_ESCALATION_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("SANDBOX_ESCALATION_INVALID_ARGUMENT"),
D::Text("SANDBOX_ESCALATION_UNAVAILABLE"),
D::Text("SANDBOX_ESCALATION_REJECTED"),
D::Text("SANDBOX_ESCALATION_CANCELLED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_WIDER_MODES() -> Value {
    const LITERAL: D = D::Object(&[("read-only", D::Array(&[D::Text("workspace-write"),
D::Text("danger-full-access")])),
("workspace-write", D::Array(&[D::Text("danger-full-access")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ESCALATION_TARGETS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("workspace-write"),
D::Text("danger-full-access")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
