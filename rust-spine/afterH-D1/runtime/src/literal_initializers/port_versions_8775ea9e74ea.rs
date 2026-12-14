#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_VERSION_LIST_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("versions"),
D::Text("time"),
D::Text("dist-tags")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VERSION_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("name"),
D::Text("version"),
D::Text("engines"),
D::Text("peerDependencies"),
D::Text("deprecated"),
D::Text("dsh")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
