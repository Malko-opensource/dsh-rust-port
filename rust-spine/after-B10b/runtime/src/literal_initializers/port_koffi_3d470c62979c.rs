#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PRIMITIVES() -> Value {
    const LITERAL: D = D::Object(&[("void", D::Number(f64::from_bits(0x0000000000000000))),
("bool", D::Number(f64::from_bits(0x3ff0000000000000))),
("char", D::Number(f64::from_bits(0x3ff0000000000000))),
("uchar", D::Number(f64::from_bits(0x3ff0000000000000))),
("int8", D::Number(f64::from_bits(0x3ff0000000000000))),
("uint8", D::Number(f64::from_bits(0x3ff0000000000000))),
("short", D::Number(f64::from_bits(0x4000000000000000))),
("ushort", D::Number(f64::from_bits(0x4000000000000000))),
("int16", D::Number(f64::from_bits(0x4000000000000000))),
("uint16", D::Number(f64::from_bits(0x4000000000000000))),
("int", D::Number(f64::from_bits(0x4010000000000000))),
("uint", D::Number(f64::from_bits(0x4010000000000000))),
("int32", D::Number(f64::from_bits(0x4010000000000000))),
("uint32", D::Number(f64::from_bits(0x4010000000000000))),
("float", D::Number(f64::from_bits(0x4010000000000000))),
("float32", D::Number(f64::from_bits(0x4010000000000000))),
("long", D::Number(f64::from_bits(0x4020000000000000))),
("ulong", D::Number(f64::from_bits(0x4020000000000000))),
("longlong", D::Number(f64::from_bits(0x4020000000000000))),
("ulonglong", D::Number(f64::from_bits(0x4020000000000000))),
("int64", D::Number(f64::from_bits(0x4020000000000000))),
("uint64", D::Number(f64::from_bits(0x4020000000000000))),
("double", D::Number(f64::from_bits(0x4020000000000000))),
("float64", D::Number(f64::from_bits(0x4020000000000000))),
("str", D::Number(f64::from_bits(0x4020000000000000))),
("str16", D::Number(f64::from_bits(0x4020000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
