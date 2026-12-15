#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_constants() -> Value {
    const LITERAL: D = D::Object(&[("F_OK", D::Number(f64::from_bits(0x0000000000000000))),
("R_OK", D::Number(f64::from_bits(0x4010000000000000))),
("W_OK", D::Number(f64::from_bits(0x4000000000000000))),
("X_OK", D::Number(f64::from_bits(0x3ff0000000000000))),
("COPYFILE_EXCL", D::Number(f64::from_bits(0x3ff0000000000000))),
("O_RDONLY", D::Number(f64::from_bits(0x0000000000000000))),
("O_WRONLY", D::Number(f64::from_bits(0x3ff0000000000000))),
("O_RDWR", D::Number(f64::from_bits(0x4000000000000000))),
("O_CREAT", D::Number(f64::from_bits(0x4050000000000000))),
("O_TRUNC", D::Number(f64::from_bits(0x4080000000000000))),
("O_APPEND", D::Number(f64::from_bits(0x4090000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
