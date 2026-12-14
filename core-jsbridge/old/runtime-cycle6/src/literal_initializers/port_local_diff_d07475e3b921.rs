#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DIFF() -> Value {
    const LITERAL: D = D::Array(&[D::Text("-c"),
D::Text("core.quotePath=false"),
D::Text("diff"),
D::Text("--no-ext-diff"),
D::Text("--no-textconv"),
D::Text("--submodule=short"),
D::Text("--ignore-submodules=dirty"),
D::Text("--no-color"),
D::Text("-M"),
D::Text("--src-prefix=a/"),
D::Text("--dst-prefix=b/")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
