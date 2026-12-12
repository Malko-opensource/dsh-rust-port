#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_emptyRecord() -> Value {
    const LITERAL: D = D::Object(&[("completedTurn", D::Number(f64::from_bits(0x0000000000000000))),
("failed", D::Bool(false)),
("readTurn", D::Number(f64::from_bits(0x0000000000000000))),
("manualUnread", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
