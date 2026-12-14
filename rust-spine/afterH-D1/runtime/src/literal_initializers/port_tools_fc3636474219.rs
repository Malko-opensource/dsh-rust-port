#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_listParameters() -> Value {
    const LITERAL: D = D::Object(&[("server", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("description", D::Text("Configured MCP server name."))])),
("cursor", D::Object(&[("type", D::Text("string")),
("description", D::Text("Continuation cursor returned by this server."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
