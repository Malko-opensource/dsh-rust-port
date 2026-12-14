#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LOOPBACK_NO_PROXY() -> Value {
    const LITERAL: D = D::Array(&[D::Text("localhost"),
D::Text("127.0.0.1"),
D::Text("::1"),
D::Text("[::1]")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_POLICY_ENV_NAMES() -> Value {
    const LITERAL: D = D::Object(&[("httpProxy", D::Array(&[D::Text("http_proxy"),
D::Text("HTTP_PROXY")])),
("httpsProxy", D::Array(&[D::Text("https_proxy"),
D::Text("HTTPS_PROXY")])),
("noProxy", D::Array(&[D::Text("no_proxy"),
D::Text("NO_PROXY")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DIRECT_POLICY() -> Value {
    const LITERAL: D = D::Object(&[("noProxy", D::Text("")),
("source", D::Text("none"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ABSENT() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("absent"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
