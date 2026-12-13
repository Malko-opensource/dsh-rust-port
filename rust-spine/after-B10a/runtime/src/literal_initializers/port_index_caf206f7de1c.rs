#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("connection"),
D::Text("sessionQuery"),
D::Text("sessionController"),
D::Text("workspaceFiles"),
D::Text("fs"),
D::Text("sandboxPolicy"),
D::Text("workspaceChanges")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
