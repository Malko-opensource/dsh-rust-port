#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_HANDSHAKE_LIMITS() -> Value {
    const LITERAL: D = D::Object(&[("maxFrameBytes", D::Number(f64::from_bits(0x40f0000000000000))),
("maxMessageBytes", D::Number(f64::from_bits(0x40f0000000000000))),
("maxPending", D::Number(f64::from_bits(0x3ff0000000000000))),
("cancelGraceMs", D::Number(f64::from_bits(0x40c3880000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
