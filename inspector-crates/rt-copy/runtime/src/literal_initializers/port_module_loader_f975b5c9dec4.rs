#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DEFAULT_CONDITIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("browser"),
D::Text("require"),
D::Text("import"),
D::Text("default")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EXTENSIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text(".js"),
D::Text(".json"),
D::Text(".mjs"),
D::Text(".cjs")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
