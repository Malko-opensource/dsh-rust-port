#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_OWNER_PACKAGES() -> Value {
    const LITERAL: D = D::Object(&[("deepseek-account", D::Text("@deepseek-ai/dsh-llm-deepseek-account")),
("deepseek-official", D::Text("@deepseek-ai/dsh-llm-deepseek-api-key"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
