#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SYSCALLS() -> Value {
    const LITERAL: D = D::Object(&[("x64", D::Object(&[("read", D::Number(f64::from_bits(0x0000000000000000))),
("select", D::Number(f64::from_bits(0x4037000000000000))),
("pselect", D::Number(f64::from_bits(0x4070e00000000000))),
("poll", D::Number(f64::from_bits(0x401c000000000000))),
("ppoll", D::Number(f64::from_bits(0x4070f00000000000))),
("epollWait", D::Number(f64::from_bits(0x406d000000000000))),
("epollPwait", D::Number(f64::from_bits(0x4071900000000000)))])),
("arm64", D::Object(&[("read", D::Number(f64::from_bits(0x404f800000000000))),
("pselect", D::Number(f64::from_bits(0x4052000000000000))),
("ppoll", D::Number(f64::from_bits(0x4052400000000000))),
("epollPwait", D::Number(f64::from_bits(0x4036000000000000)))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
