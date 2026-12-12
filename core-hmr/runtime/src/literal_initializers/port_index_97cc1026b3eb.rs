#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("pluginManager"),
D::Text("agents"),
D::Text("subagents"),
D::Text("profileContext"),
D::Text("skills"),
D::Text("actionCards")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
