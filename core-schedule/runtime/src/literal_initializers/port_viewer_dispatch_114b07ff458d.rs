#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_VIEWER_TOP_LEVEL_FILES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("manifest.webmanifest"),
D::Text("favicon.svg"),
D::Text("favicon-dark.svg")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
