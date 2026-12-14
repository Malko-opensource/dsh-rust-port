#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REPLY_KIND() -> Value {
    const LITERAL: D = D::Object(&[("delivered", D::Number(f64::from_bits(0x3ff0000000000000))),
("failed", D::Number(f64::from_bits(0x4000000000000000))),
("released", D::Number(f64::from_bits(0x4008000000000000))),
("invalidated", D::Number(f64::from_bits(0x4010000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
