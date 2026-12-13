#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REMOVED_CONFIG_KEYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("maxMembers"),
D::Text("maxMessageBytes"),
D::Text("disposalTimeoutMs")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
