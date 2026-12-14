#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_TITLE_LANGUAGES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("en"),
D::Text("zh"),
D::Text("ja"),
D::Text("es"),
D::Text("fr"),
D::Text("de"),
D::Text("ru"),
D::Text("pt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
