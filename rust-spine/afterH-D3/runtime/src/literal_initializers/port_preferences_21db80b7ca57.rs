#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PROVIDER_PREFERENCES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("bing"),
D::Text("google"),
D::Text("deepseek-account"),
D::Text("deepseek-official")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
