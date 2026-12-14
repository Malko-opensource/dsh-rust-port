#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LSP_OPERATIONS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("goToDefinition"),
D::Text("findReferences"),
D::Text("goToImplementation"),
D::Text("hover")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
