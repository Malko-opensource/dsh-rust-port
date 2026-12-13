#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FIBER_STATE() -> Value {
    const LITERAL: D = D::Object(&[("PENDING", D::Number(f64::from_bits(0x0000000000000000))),
("LOADING", D::Number(f64::from_bits(0x3ff0000000000000))),
("ACTIVE", D::Number(f64::from_bits(0x4000000000000000))),
("FAILED", D::Number(f64::from_bits(0x4008000000000000))),
("DISPOSED", D::Number(f64::from_bits(0x4010000000000000))),
("UNLOADING", D::Number(f64::from_bits(0x4014000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
