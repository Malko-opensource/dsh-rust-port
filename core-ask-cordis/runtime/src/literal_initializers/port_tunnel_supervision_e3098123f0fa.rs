#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CREDENTIAL_REFUSAL_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("owner credential required"),
D::Text("owner credential invalid")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
