#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_RESTORED_FILES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("package.json"),
D::Text("pnpm-lock.yaml")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_INSPECT_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("name"),
D::Text("version"),
D::Text("description"),
D::Text("dsh")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
