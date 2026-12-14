#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("terminals"),
D::Text("terminalController"),
D::Text("sandboxPolicy"),
D::Text("tools"),
D::Text("systemPrompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
