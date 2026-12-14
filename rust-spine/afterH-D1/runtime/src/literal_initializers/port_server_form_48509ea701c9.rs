#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FORM_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("serverName"),
D::Text("transport"),
D::Text("url"),
D::Text("headers"),
D::Text("command"),
D::Text("args"),
D::Text("env"),
D::Text("cwd"),
D::Text("enabled"),
D::Text("oauth")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_OAUTH_FORM_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("clientId"),
D::Text("scope")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
