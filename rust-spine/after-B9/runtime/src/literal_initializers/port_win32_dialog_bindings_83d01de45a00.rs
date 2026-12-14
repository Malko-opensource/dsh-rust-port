#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DPI_AWARENESS_CONTEXTS() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0xc010000000000000)),
D::Number(f64::from_bits(0xc008000000000000)),
D::Number(f64::from_bits(0xc000000000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
