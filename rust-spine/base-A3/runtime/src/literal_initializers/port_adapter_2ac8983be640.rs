#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ANTHROPIC_TOOL_UPDATE_PLACEHOLDER() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("DeferredToolPlaceholder")),
("description", D::Text("Reserved placeholder that keeps deferred tool loading active; never call this tool.")),
("parameters", D::Object(&[("type", D::Text("object")),
("properties", D::Object(&[]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
