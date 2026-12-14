#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DIRECT_ROUTE() -> Value {
    const LITERAL: D = D::Object(&[("proxied", D::Bool(false))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
