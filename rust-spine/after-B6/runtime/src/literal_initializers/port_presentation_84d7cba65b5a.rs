#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CHECK() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("check"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_LINK_APP() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("link-app"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SIGN_IN() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("sign-in"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SIGN_OUT() -> Value {
    const LITERAL: D = D::Object(&[("kind", D::Text("start")),
("operation", D::Text("sign-out"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
