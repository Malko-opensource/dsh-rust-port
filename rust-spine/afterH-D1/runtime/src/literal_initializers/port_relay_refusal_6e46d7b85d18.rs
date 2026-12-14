#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_RELAY_REFUSAL_STATUSES() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x4079100000000000)),
D::Number(f64::from_bits(0x4079300000000000)),
D::Number(f64::from_bits(0x4079400000000000)),
D::Number(f64::from_bits(0x4079a00000000000)),
D::Number(f64::from_bits(0x407aa00000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
