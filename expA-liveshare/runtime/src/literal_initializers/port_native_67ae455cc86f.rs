#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FRAME_FORWARDING_CAPABILITIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("transferable-tx"),
D::Text("producer-local-handles")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
