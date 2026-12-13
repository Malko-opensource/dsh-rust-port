#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DEFAULT_BASH_ARGS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("--noprofile"),
D::Text("--norc"),
D::Text("-i")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DEFAULT_PWSH_ARGS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("-NoLogo"),
D::Text("-NoProfile")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
