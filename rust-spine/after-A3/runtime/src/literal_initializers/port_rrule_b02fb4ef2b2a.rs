#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CYCLE_PERIODS() -> Value {
    const LITERAL: D = D::Object(&[("MINUTELY", D::Number(f64::from_bits(0x41a9144740000000))),
("HOURLY", D::Number(f64::from_bits(0x414ac04c00000000))),
("DAILY", D::Number(f64::from_bits(0x4101d58800000000))),
("WEEKLY", D::Number(f64::from_bits(0x40d461c000000000))),
("MONTHLY", D::Number(f64::from_bits(0x40b2c00000000000))),
("YEARLY", D::Number(f64::from_bits(0x4079000000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_WEEKDAYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("MO"),
D::Text("TU"),
D::Text("WE"),
D::Text("TH"),
D::Text("FR"),
D::Text("SA"),
D::Text("SU")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SUPPORTED_PARTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("FREQ"),
D::Text("INTERVAL"),
D::Text("COUNT"),
D::Text("UNTIL"),
D::Text("WKST"),
D::Text("BYSECOND"),
D::Text("BYMINUTE"),
D::Text("BYHOUR"),
D::Text("BYDAY"),
D::Text("BYMONTHDAY"),
D::Text("BYYEARDAY"),
D::Text("BYWEEKNO"),
D::Text("BYMONTH"),
D::Text("BYSETPOS")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TIME_PARTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("BYHOUR"),
D::Text("BYMINUTE"),
D::Text("BYSECOND")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
