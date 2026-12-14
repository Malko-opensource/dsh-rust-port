#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLIENT_CAPABILITIES() -> Value {
    const LITERAL: D = D::Object(&[("general", D::Object(&[("positionEncodings", D::Array(&[D::Text("utf-16")]))])),
("workspace", D::Object(&[("workspaceFolders", D::Bool(true)),
("configuration", D::Bool(true))])),
("textDocument", D::Object(&[("synchronization", D::Object(&[("dynamicRegistration", D::Bool(false))])),
("hover", D::Object(&[("contentFormat", D::Array(&[D::Text("markdown"),
D::Text("plaintext")]))])),
("definition", D::Object(&[("linkSupport", D::Bool(true))])),
("implementation", D::Object(&[("linkSupport", D::Bool(true))])),
("references", D::Object(&[]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
