#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PLUGIN_MANAGER_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("PLUGIN_MANAGER_PROFILE_READ_FAILED"),
D::Text("PLUGIN_MANAGER_UNAVAILABLE")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
