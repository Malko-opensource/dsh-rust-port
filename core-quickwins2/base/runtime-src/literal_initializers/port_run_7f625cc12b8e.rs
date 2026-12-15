#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CODEX_PERMISSION_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("never"),
D::Text("approve-for-me"),
D::Text("dangerously-bypass-approvals-and-sandbox")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
