#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SCHEMA_TYPES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("object"),
D::Text("array"),
D::Text("string"),
D::Text("number"),
D::Text("integer"),
D::Text("boolean"),
D::Text("null")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_ONE_OF_SIBLING_KEYWORDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("properties"),
D::Text("required"),
D::Text("additionalProperties"),
D::Text("items"),
D::Text("enum"),
D::Text("const")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
