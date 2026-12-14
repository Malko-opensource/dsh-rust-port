#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLIENT_RUNTIME_OPERATIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("evaluate"),
D::Text("get-properties"),
D::Text("call-function"),
D::Text("await-promise"),
D::Text("release-object"),
D::Text("release-object-group"),
D::Text("global-lexical-scope-names")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
