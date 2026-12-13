#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_constants() -> Value {
    const LITERAL: D = D::Object(&[("signals", D::Object(&[("SIGHUP", D::Number(f64::from_bits(0x3ff0000000000000))),
("SIGINT", D::Number(f64::from_bits(0x4000000000000000))),
("SIGQUIT", D::Number(f64::from_bits(0x4008000000000000))),
("SIGILL", D::Number(f64::from_bits(0x4010000000000000))),
("SIGTRAP", D::Number(f64::from_bits(0x4014000000000000))),
("SIGABRT", D::Number(f64::from_bits(0x4018000000000000))),
("SIGBUS", D::Number(f64::from_bits(0x401c000000000000))),
("SIGFPE", D::Number(f64::from_bits(0x4020000000000000))),
("SIGKILL", D::Number(f64::from_bits(0x4022000000000000))),
("SIGUSR1", D::Number(f64::from_bits(0x4024000000000000))),
("SIGSEGV", D::Number(f64::from_bits(0x4026000000000000))),
("SIGUSR2", D::Number(f64::from_bits(0x4028000000000000))),
("SIGPIPE", D::Number(f64::from_bits(0x402a000000000000))),
("SIGALRM", D::Number(f64::from_bits(0x402c000000000000))),
("SIGTERM", D::Number(f64::from_bits(0x402e000000000000)))])),
("errno", D::Object(&[])),
("priority", D::Object(&[]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
