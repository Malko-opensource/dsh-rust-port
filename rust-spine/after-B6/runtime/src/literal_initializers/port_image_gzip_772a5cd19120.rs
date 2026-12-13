#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_GZIP_MAGIC() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x403f000000000000)),
D::Number(f64::from_bits(0x4061600000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
