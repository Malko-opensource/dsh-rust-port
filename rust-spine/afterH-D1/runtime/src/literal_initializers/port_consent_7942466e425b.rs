#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CONSENT_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("allow"),
D::Text("elicit")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
