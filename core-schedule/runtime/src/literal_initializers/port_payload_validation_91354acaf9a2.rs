#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SUBAGENT_DESCRIPTOR_VERSIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x3ff0000000000000)),
D::Number(f64::from_bits(0x4000000000000000)),
D::Number(f64::from_bits(0x4008000000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
