#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DEFAULT_FILE_SEARCH_EXCLUDED_DIRECTORIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text(".git"),
D::Text("node_modules"),
D::Text("dist"),
D::Text("build"),
D::Text("out"),
D::Text("coverage"),
D::Text("target"),
D::Text(".next"),
D::Text(".nuxt"),
D::Text(".turbo"),
D::Text(".venv"),
D::Text("__pycache__"),
D::Text(".pytest_cache"),
D::Text(".mypy_cache"),
D::Text(".gradle")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
