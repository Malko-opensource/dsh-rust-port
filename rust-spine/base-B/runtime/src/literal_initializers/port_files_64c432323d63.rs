#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_README_NAMES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("README.md"),
D::Text("readme.md"),
D::Text("Readme.md"),
D::Text("README.markdown"),
D::Text("README")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_NPM_FILE_SOURCES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("jsdelivr"),
D::Text("unpkg"),
D::Text("npmmirror")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
