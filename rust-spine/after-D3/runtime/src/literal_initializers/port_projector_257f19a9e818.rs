#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LOADER_EXPRESSION_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("properties", D::Object(&[("__jsExpr", D::Object(&[("type", D::Text("string"))]))])),
("required", D::Array(&[D::Text("__jsExpr")])),
("description", D::Text("Inert representation of a YAML !!js scalar from the Cordis entry-list parser. Its result is evaluated and validated only at runtime. Extra marker-object fields are ignored by interpolation."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
