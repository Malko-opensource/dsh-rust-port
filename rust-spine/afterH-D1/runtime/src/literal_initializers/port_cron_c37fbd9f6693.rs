#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CRON_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Object(&[("name", D::Text("minute")),
("min", D::Number(f64::from_bits(0x0000000000000000))),
("max", D::Number(f64::from_bits(0x404d800000000000))),
("canonicalMax", D::Number(f64::from_bits(0x404d800000000000)))]),
D::Object(&[("name", D::Text("hour")),
("min", D::Number(f64::from_bits(0x0000000000000000))),
("max", D::Number(f64::from_bits(0x4037000000000000))),
("canonicalMax", D::Number(f64::from_bits(0x4037000000000000)))]),
D::Object(&[("name", D::Text("day-of-month")),
("min", D::Number(f64::from_bits(0x3ff0000000000000))),
("max", D::Number(f64::from_bits(0x403f000000000000))),
("canonicalMax", D::Number(f64::from_bits(0x403f000000000000)))]),
D::Object(&[("name", D::Text("month")),
("min", D::Number(f64::from_bits(0x3ff0000000000000))),
("max", D::Number(f64::from_bits(0x4028000000000000))),
("canonicalMax", D::Number(f64::from_bits(0x4028000000000000)))]),
D::Object(&[("name", D::Text("day-of-week")),
("min", D::Number(f64::from_bits(0x0000000000000000))),
("max", D::Number(f64::from_bits(0x401c000000000000))),
("canonicalMax", D::Number(f64::from_bits(0x4018000000000000)))])]);
    crate::data_values::instantiate_literal(&LITERAL)
}
