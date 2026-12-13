#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_UNREACHABLE() -> Value {
    const LITERAL: D = D::Object(&[("code", D::Text("WEB_FETCH_NETWORK_UNREACHABLE")),
("summary", D::Text("the network or host is unreachable")),
("systemCodes", D::Array(&[D::Text("ENETUNREACH"),
D::Text("EHOSTUNREACH"),
D::Text("ENETDOWN"),
D::Text("EHOSTDOWN")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_UNCLASSIFIED() -> Value {
    const LITERAL: D = D::Object(&[("code", D::Text("WEB_FETCH_NETWORK_ERROR")),
("summary", D::Text("the network request failed"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
