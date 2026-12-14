#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_TSC_OWNED_DIAGNOSTICS() -> Value {
    const LITERAL: D = D::Object(&[("checkDiagnostics", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
