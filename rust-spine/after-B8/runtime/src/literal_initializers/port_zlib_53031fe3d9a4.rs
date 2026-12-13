#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_constants() -> Value {
    const LITERAL: D = D::Object(&[("ZSTD_c_compressionLevel", D::Number(f64::from_bits(0x4059000000000000))),
("ZSTD_c_checksumFlag", D::Number(f64::from_bits(0x4069200000000000))),
("ZSTD_e_continue", D::Number(f64::from_bits(0x0000000000000000))),
("ZSTD_e_flush", D::Number(f64::from_bits(0x3ff0000000000000))),
("ZSTD_e_end", D::Number(f64::from_bits(0x4000000000000000))),
("ZSTD_CLEVEL_DEFAULT", D::Number(f64::from_bits(0x4008000000000000))),
("Z_NO_FLUSH", D::Number(f64::from_bits(0x0000000000000000))),
("Z_SYNC_FLUSH", D::Number(f64::from_bits(0x4000000000000000))),
("Z_FINISH", D::Number(f64::from_bits(0x4010000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
