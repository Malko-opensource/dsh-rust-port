#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BASE_REF_PREFIXES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("refs/heads/"),
D::Text("refs/remotes/")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
