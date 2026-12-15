#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FAILURE_STATUS() -> Value {
    const LITERAL: D = D::Object(&[("too-large", D::Number(f64::from_bits(0x4079d00000000000))),
("network", D::Number(f64::from_bits(0x407f600000000000))),
("denied", D::Number(f64::from_bits(0x4079300000000000))),
("git-unavailable", D::Number(f64::from_bits(0x407f700000000000))),
("invalid", D::Number(f64::from_bits(0x4079000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
