#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_NULL_STATS() -> Value {
    const LITERAL: D = D::Object(&[("directory", D::Bool(false)),
("size", D::Number(f64::from_bits(0x0000000000000000))),
("mtimeMs", D::Number(f64::from_bits(0x0000000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
