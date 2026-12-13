#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REMOTE_CLIENT_FILES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("typert.remote-client.js"),
D::Text("typert.remote-client.d.ts"),
D::Text("typert.remote-client.d.ts.map")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
